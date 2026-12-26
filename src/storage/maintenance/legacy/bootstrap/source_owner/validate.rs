mod handles;
mod headers;
mod state;

use super::super::LegacySourceOwner;
use super::names;
use crate::storage::locks::{FixedControlError, RootedDirectory};
use std::fs::File;

impl LegacySourceOwner {
    pub(in crate::storage::maintenance::legacy::bootstrap) fn matches_current_files(
        &self,
        root: &RootedDirectory,
        gate: &File,
        state: &File,
    ) -> Result<(), FixedControlError> {
        state::verify(self, state)?;
        let names = names::for_source(self.staging, self.binding.kind);
        let _named_owner = handles::verify(self, root, gate, names.owner)?;
        headers::verify(self, gate)
    }
}
