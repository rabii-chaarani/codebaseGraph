use std::path::Path;

use crate::storage::{
    locks,
    maintenance::lifecycle::controls::{PreparedTerminalWorkspace, WorkspaceRemovalScope},
};

use super::super::errors::fixed_invalid;
use super::super::record::{spec::RemovalSpec, RemovalState};
use super::site::Site;

mod issue;

pub(super) struct Intent {
    pub(super) spec: RemovalSpec,
    pub(super) terminal: Option<WorkspaceRemovalScope>,
}

pub(super) fn observe(
    root: &Path,
    site: &Site<'_>,
    state: RemovalState,
    reference: (
        locks::FileIdentity,
        locks::FileIdentity,
        [u8; 32],
        locks::FileIdentity,
    ),
    startup: locks::FileIdentity,
    terminal: Option<&PreparedTerminalWorkspace>,
) -> Result<Intent, locks::FixedControlError> {
    let intent = match state {
        RemovalState::Removing(spec) => Intent {
            spec,
            terminal: None,
        },
        RemovalState::Idle => issue::spec(root, site, reference, startup, terminal)?,
    };
    let spec = &intent.spec;
    if spec.parent != site.identity
        || spec.parent_path != site.path_digest
        || &spec.name[..usize::from(spec.name_len)] != site.name
    {
        return Err(fixed_invalid());
    }
    Ok(intent)
}

impl Intent {
    fn initial(spec: RemovalSpec, terminal: WorkspaceRemovalScope) -> Self {
        Self {
            spec,
            terminal: Some(terminal),
        }
    }
}
