mod gate;
mod identity;

use super::RootProof;
use crate::storage::locks::{FixedControlError, LockedFile, RootedDirectory};
use std::fs::File;
use {
    crate::storage::maintenance::legacy::guard::ADMIN_GATE,
    crate::storage::maintenance::legacy::guard::ADMIN_OWNER,
    crate::storage::maintenance::legacy::guard::ADMIN_STATE,
};

pub(in crate::storage::maintenance::legacy::bootstrap::cohort) struct CurrentRoot {
    _owner: File,
    _state: File,
    _gate_file: File,
    _gate: LockedFile,
    pub(in crate::storage::maintenance::legacy::bootstrap::cohort) root: RootedDirectory,
}

impl RootProof {
    pub(in crate::storage::maintenance::legacy::bootstrap::cohort) fn reopen(
        &self,
    ) -> Result<Option<CurrentRoot>, FixedControlError> {
        let root = RootedDirectory::open_readonly_root(&self.path, self.binding.root)?;
        let gate = gate::lock(&self.path)?;
        let gate_file = root.open_readonly_file(ADMIN_GATE)?;
        let state = root.open_readonly_file(ADMIN_STATE)?;
        self.state_stamp.recheck(&state)?;
        self.state_stamp.recheck(&self.state_pin)?;
        let owner = root.open_readonly_file(ADMIN_OWNER)?;
        if !identity::matches(self, &gate, &gate_file, &owner)? {
            return Ok(None);
        }
        Ok(Some(CurrentRoot {
            _owner: owner,
            _state: state,
            _gate_file: gate_file,
            _gate: gate,
            root,
        }))
    }
}
