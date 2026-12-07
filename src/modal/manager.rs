use crate::modal::state::{
    ActiveModal, DeleteStatus, DeleteTarget, DismissReason, EnvironmentDraft, ModalId, ModalKind,
    ModalPolicy,
};

#[derive(Debug, Default)]
pub struct ModalManager {
    active: Option<ActiveModal>,
    next_id: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModalOpenError {
    AlreadyOpen,
}

impl ModalManager {
    pub fn active(&self) -> Option<&ActiveModal> {
        self.active.as_ref()
    }

    pub fn is_open(&self) -> bool {
        self.active.is_some()
    }

    pub fn open(
        &mut self,
        kind: ModalKind,
        policy: ModalPolicy,
    ) -> Result<ModalId, ModalOpenError> {
        if self.active.is_some() {
            return Err(ModalOpenError::AlreadyOpen);
        }

        self.next_id = self.next_id.wrapping_add(1);
        let id = ModalId(self.next_id);
        self.active = Some(ActiveModal { id, kind, policy });

        Ok(id)
    }

    pub fn begin_delete(&mut self, id: ModalId) -> Option<DeleteTarget> {
        let active = self.active.as_mut()?;
        if active.id != id {
            return None;
        }

        match &mut active.kind {
            ModalKind::ConfirmDelete { target, status }
                if matches!(status, DeleteStatus::Ready | DeleteStatus::Failed(_)) =>
            {
                *status = DeleteStatus::Deleting;
                Some(target.clone())
            }
            _ => None,
        }
    }

    pub fn fail_delete(&mut self, id: ModalId, error: String) -> bool {
        let Some(active) = self.active.as_mut() else {
            return false;
        };

        if active.id != id {
            return false;
        }

        let ModalKind::ConfirmDelete { status, .. } = &mut active.kind else {
            return false;
        };

        if !matches!(status, DeleteStatus::Deleting) {
            return false;
        }

        *status = DeleteStatus::Failed(error);
        true
    }

    pub fn environment_draft(&self, id: ModalId) -> Option<&EnvironmentDraft> {
        let active = self.active.as_ref()?;
        if active.id != id {
            return None;
        }

        match &active.kind {
            ModalKind::EnvironmentEditor { draft } => Some(draft),
            _ => None,
        }
    }

    pub fn environment_draft_mut(&mut self, id: ModalId) -> Option<&mut EnvironmentDraft> {
        let active = self.active.as_mut()?;
        if active.id != id {
            return None;
        }

        match &mut active.kind {
            ModalKind::EnvironmentEditor { draft } => Some(draft),
            _ => None,
        }
    }

    pub fn mark_curl_copied(&mut self, id: ModalId) -> bool {
        let Some(active) = self.active.as_mut() else {
            return false;
        };

        if active.id != id {
            return false;
        }

        let ModalKind::CurlPreview { copied, .. } = &mut active.kind else {
            return false;
        };

        *copied = true;
        true
    }

    pub fn dismiss(&mut self, id: ModalId, reason: DismissReason) -> bool {
        let Some(active) = self.active.as_ref() else {
            return false;
        };

        if active.id != id || active.kind.is_busy() {
            return false;
        }

        let allowed = match reason {
            DismissReason::CloseButton => true,
            DismissReason::Backdrop => active.policy.close_on_backdrop,
            DismissReason::Escape => active.policy.close_on_escape,
        };

        if allowed {
            self.active = None;
        }

        allowed
    }

    pub fn close_if_current(&mut self, id: ModalId) -> bool {
        if self.active.as_ref().is_some_and(|modal| modal.id == id) {
            self.active = None;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_modal_can_be_open_at_a_time() {
        let mut manager = ModalManager::default();
        let first = manager
            .open(
                ModalKind::CurlPreview {
                    command: "curl example.test".into(),
                    copied: false,
                },
                ModalPolicy::PREVIEW,
            )
            .unwrap();

        assert!(manager.is_open());
        assert!(matches!(
            manager.open(
                ModalKind::CurlPreview {
                    command: String::new(),
                    copied: false,
                },
                ModalPolicy::PREVIEW,
            ),
            Err(ModalOpenError::AlreadyOpen)
        ));
        assert!(manager.close_if_current(first));
        assert!(!manager.is_open());
    }

    #[test]
    fn dismiss_obeys_policy_and_busy_state() {
        let mut manager = ModalManager::default();
        let id = manager
            .open(
                ModalKind::ConfirmDelete {
                    target: DeleteTarget::Request(7),
                    status: DeleteStatus::Ready,
                },
                ModalPolicy::CONFIRM,
            )
            .unwrap();

        assert!(!manager.dismiss(id, DismissReason::Backdrop));
        assert!(manager.dismiss(id, DismissReason::Escape));

        let id = manager
            .open(
                ModalKind::ConfirmDelete {
                    target: DeleteTarget::Request(7),
                    status: DeleteStatus::Ready,
                },
                ModalPolicy::CONFIRM,
            )
            .unwrap();
        assert_eq!(manager.begin_delete(id), Some(DeleteTarget::Request(7)));
        assert!(!manager.dismiss(id, DismissReason::Escape));
        assert!(!manager.dismiss(id, DismissReason::CloseButton));
    }

    #[test]
    fn environment_editor_requires_explicit_close_or_escape() {
        let mut manager = ModalManager::default();
        let id = manager
            .open(
                ModalKind::EnvironmentEditor {
                    draft: EnvironmentDraft::from_profile(
                        &crate::domain::environment::EnvironmentProfile::default(),
                    ),
                },
                ModalPolicy::EDITOR,
            )
            .unwrap();

        assert!(!manager.dismiss(id, DismissReason::Backdrop));
        assert!(manager.dismiss(id, DismissReason::Escape));
    }

    #[test]
    fn failed_delete_can_be_retried() {
        let mut manager = ModalManager::default();
        let target = DeleteTarget::Folder(12);
        let id = manager
            .open(
                ModalKind::ConfirmDelete {
                    target: target.clone(),
                    status: DeleteStatus::Ready,
                },
                ModalPolicy::CONFIRM,
            )
            .unwrap();

        assert_eq!(manager.begin_delete(id), Some(target.clone()));
        assert!(manager.fail_delete(id, "foreign key constraint".to_owned()));
        assert_eq!(manager.begin_delete(id), Some(target));
    }

    #[test]
    fn curl_preview_can_mark_command_as_copied() {
        let mut manager = ModalManager::default();
        let id = manager
            .open(
                ModalKind::CurlPreview {
                    command: "curl example.test".into(),
                    copied: false,
                },
                ModalPolicy::PREVIEW,
            )
            .unwrap();

        assert!(manager.mark_curl_copied(id));
        assert!(matches!(
            manager.active().map(ActiveModal::kind),
            Some(ModalKind::CurlPreview { copied: true, .. })
        ));
    }

    #[test]
    fn stale_async_completion_cannot_close_a_new_modal() {
        let mut manager = ModalManager::default();
        let first = manager
            .open(
                ModalKind::CurlPreview {
                    command: "first".into(),
                    copied: false,
                },
                ModalPolicy::PREVIEW,
            )
            .unwrap();
        assert!(manager.close_if_current(first));

        let second = manager
            .open(
                ModalKind::CurlPreview {
                    command: "second".into(),
                    copied: false,
                },
                ModalPolicy::PREVIEW,
            )
            .unwrap();

        assert!(!manager.close_if_current(first));
        assert_eq!(manager.active().map(ActiveModal::id), Some(second));
    }
}
