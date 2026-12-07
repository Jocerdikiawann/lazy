use crate::modal::state::{DeleteTarget, DismissReason, ModalId, ModalKind, ModalPolicy};

#[derive(Debug, Clone)]
pub enum ModalEvent {
    Open {
        kind: ModalKind,
        policy: ModalPolicy,
    },
    Dismiss {
        id: ModalId,
        reason: DismissReason,
    },
    ConfirmDelete {
        id: ModalId,
    },
    CurlCopied {
        id: ModalId,
    },
    EnvironmentNameChanged {
        id: ModalId,
        value: String,
    },
    EnvironmentVariableKeyChanged {
        id: ModalId,
        variable_id: u64,
        value: String,
    },
    EnvironmentVariableValueChanged {
        id: ModalId,
        variable_id: u64,
        value: String,
    },
    EnvironmentVariableEnabledChanged {
        id: ModalId,
        variable_id: u64,
        enabled: bool,
    },
    EnvironmentVariableSecretChanged {
        id: ModalId,
        variable_id: u64,
        secret: bool,
    },
    EnvironmentVariableAdded {
        id: ModalId,
    },
    EnvironmentVariableRemoved {
        id: ModalId,
        variable_id: u64,
    },
    SaveEnvironment {
        id: ModalId,
    },
    DeleteFinished {
        id: ModalId,
        target: DeleteTarget,
        result: Result<(), String>,
    },
}
