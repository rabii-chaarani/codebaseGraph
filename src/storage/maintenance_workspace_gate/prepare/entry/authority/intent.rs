use std::path::Path;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_controls::PreparedTerminalWorkspace;

use super::super::super::intent::{self, Intent};
use super::super::super::site::Site;
use super::PreparedAuthority;

impl PreparedAuthority {
    pub(in crate::storage::maintenance_workspace_gate::prepare::entry) fn intent(
        &self,
        root: &Path,
        site: &Site<'_>,
        terminal: Option<&PreparedTerminalWorkspace>,
    ) -> Result<Intent, FixedControlError> {
        intent::observe(
            root,
            site,
            self.authority.transport.state,
            self.reference,
            self.authority.gate_stamp.identity(),
            terminal,
        )
    }
}
