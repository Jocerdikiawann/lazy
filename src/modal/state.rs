use std::collections::HashSet;

use crate::domain::environment::{EnvironmentProfile, EnvironmentVariable};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ModalId(pub(super) i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DismissReason {
    CloseButton,
    Backdrop,
    Escape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModalPolicy {
    pub close_on_backdrop: bool,
    pub close_on_escape: bool,
}

impl ModalPolicy {
    pub const CONFIRM: Self = Self {
        close_on_backdrop: false,
        close_on_escape: true,
    };

    pub const PREVIEW: Self = Self {
        close_on_backdrop: true,
        close_on_escape: true,
    };

    pub const EDITOR: Self = Self {
        close_on_backdrop: false,
        close_on_escape: true,
    };
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteTarget {
    Request(i64),
    Folder(i64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeleteStatus {
    Ready,
    Deleting,
    Failed(String),
}

#[derive(Debug, Clone)]
pub struct EnvironmentDraft {
    pub name: String,
    pub variables: Vec<EnvironmentVariable>,
    pub error: Option<String>,
    next_variable_id: u64,
}

impl EnvironmentDraft {
    pub fn from_profile(profile: &EnvironmentProfile) -> Self {
        let next_variable_id = profile
            .variables
            .iter()
            .map(|variable| variable.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);

        Self {
            name: profile.name.clone(),
            variables: profile.variables.clone(),
            error: None,
            next_variable_id,
        }
    }

    pub fn add_variable(&mut self) {
        let id = self.next_variable_id;
        self.next_variable_id = self.next_variable_id.saturating_add(1);
        self.variables.push(EnvironmentVariable {
            id,
            key: String::new(),
            value: String::new(),
            enabled: true,
            secret: false,
        });
        self.error = None;
    }

    pub fn remove_variable(&mut self, variable_id: u64) {
        self.variables.retain(|variable| variable.id != variable_id);
        self.error = None;
    }

    pub fn set_name(&mut self, value: String) {
        self.name = value;
        self.error = None;
    }

    pub fn set_variable_key(&mut self, variable_id: u64, value: String) {
        let changed = if let Some(variable) = self
            .variables
            .iter_mut()
            .find(|variable| variable.id == variable_id)
        {
            variable.key = value;
            true
        } else {
            false
        };

        if changed {
            self.error = None;
        }
    }

    pub fn set_variable_value(&mut self, variable_id: u64, value: String) {
        let changed = if let Some(variable) = self
            .variables
            .iter_mut()
            .find(|variable| variable.id == variable_id)
        {
            variable.value = value;
            true
        } else {
            false
        };

        if changed {
            self.error = None;
        }
    }

    pub fn set_variable_enabled(&mut self, variable_id: u64, enabled: bool) {
        let changed = if let Some(variable) = self
            .variables
            .iter_mut()
            .find(|variable| variable.id == variable_id)
        {
            variable.enabled = enabled;
            true
        } else {
            false
        };

        if changed {
            self.error = None;
        }
    }

    pub fn set_variable_secret(&mut self, variable_id: u64, secret: bool) {
        let changed = if let Some(variable) = self
            .variables
            .iter_mut()
            .find(|variable| variable.id == variable_id)
        {
            variable.secret = secret;
            true
        } else {
            false
        };

        if changed {
            self.error = None;
        }
    }

    pub fn validate(&self) -> Result<EnvironmentProfile, String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("Environment name cannot be empty.".to_owned());
        }

        let mut seen = HashSet::new();
        let mut variables = Vec::with_capacity(self.variables.len());

        for variable in &self.variables {
            let key = variable.key.trim();
            let value_is_empty = variable.value.is_empty();

            if key.is_empty() && value_is_empty {
                continue;
            }

            if !is_valid_environment_key(key) {
                return Err(format!(
                    "'{}' is not a valid environment key. Use letters, numbers, and underscores; the first character must be a letter or underscore.",
                    variable.key
                ));
            }

            if !seen.insert(key.to_owned()) {
                return Err(format!("Environment key '{key}' is duplicated."));
            }

            let mut normalized = variable.clone();
            normalized.key = key.to_owned();
            variables.push(normalized);
        }

        Ok(EnvironmentProfile {
            name: name.to_owned(),
            variables,
        })
    }
}

fn is_valid_environment_key(key: &str) -> bool {
    let mut chars = key.chars();
    let Some(first) = chars.next() else {
        return false;
    };

    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

#[derive(Debug, Clone)]
pub enum ModalKind {
    ConfirmDelete {
        target: DeleteTarget,
        status: DeleteStatus,
    },
    CurlPreview {
        command: String,
        copied: bool,
    },
    EnvironmentEditor {
        draft: EnvironmentDraft,
    },
}

impl ModalKind {
    pub(super) fn is_busy(&self) -> bool {
        matches!(
            self,
            Self::ConfirmDelete {
                status: DeleteStatus::Deleting,
                ..
            }
        )
    }
}

#[derive(Debug, Clone)]
pub struct ActiveModal {
    pub(super) id: ModalId,
    pub(super) kind: ModalKind,
    pub(super) policy: ModalPolicy,
}

impl ActiveModal {
    pub fn id(&self) -> ModalId {
        self.id
    }

    pub fn kind(&self) -> &ModalKind {
        &self.kind
    }

    pub fn policy(&self) -> ModalPolicy {
        self.policy
    }
}

#[cfg(test)]
mod environment_draft_tests {
    use super::EnvironmentDraft;
    use crate::domain::environment::EnvironmentProfile;

    #[test]
    fn blank_new_rows_are_ignored_when_saving() {
        let mut draft = EnvironmentDraft::from_profile(&EnvironmentProfile::default());
        draft.add_variable();

        let profile = draft.validate().expect("blank draft row should be ignored");
        assert_eq!(profile.variables.len(), 2);
    }

    #[test]
    fn duplicate_environment_keys_are_rejected() {
        let mut draft = EnvironmentDraft::from_profile(&EnvironmentProfile::default());
        draft.variables[1].key = "BASE_URL".to_owned();

        let error = draft.validate().expect_err("duplicate keys must fail");
        assert!(error.contains("duplicated"));
    }

    #[test]
    fn invalid_environment_key_is_rejected() {
        let mut draft = EnvironmentDraft::from_profile(&EnvironmentProfile::default());
        draft.variables[0].key = "BASE-URL".to_owned();

        assert!(draft.validate().is_err());
    }

    #[test]
    fn environment_name_is_trimmed_and_saved() {
        let mut draft = EnvironmentDraft::from_profile(&EnvironmentProfile::default());
        draft.name = "  Local Dev  ".to_owned();

        let profile = draft.validate().expect("valid profile");
        assert_eq!(profile.name, "Local Dev");
    }
}
