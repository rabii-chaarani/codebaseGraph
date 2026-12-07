use std::io::ErrorKind;

use crate::storage::locks::{FileIdentity, FixedControlError, RootedDirectory};

use super::super::super::errors::fixed_invalid;
use super::Site;

impl Site<'_> {
    pub(in crate::storage::maintenance::lifecycle::workspace_gate::prepare) fn open_root(
        &self,
        expected: FileIdentity,
        initial: bool,
    ) -> Result<Option<RootedDirectory>, FixedControlError> {
        match self.directory.open_directory_readonly(self.name) {
            Ok(root) if root.identity() == expected => Ok(Some(root)),
            Ok(_) => Err(fixed_invalid()),
            Err(error) if !initial && error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }
}
