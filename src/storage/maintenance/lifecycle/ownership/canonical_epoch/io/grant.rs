use std::fs::File;
use std::path::Path;

use crate::storage::{
    locks::{FixedControlError as Error, FixedControlKind as Kind, FixedControlScratch},
    maintenance::collection::budget::{MutationGrant, ReservedBytes},
};

use super::fixed_epoch_open;

pub(in crate::storage::maintenance::lifecycle::ownership) struct EpochIo<'a> {
    pub(in crate::storage::maintenance::lifecycle::ownership) read: &'a mut ReservedBytes,
    pub(in crate::storage::maintenance::lifecycle::ownership) scratch: &'a mut FixedControlScratch,
    pub(in crate::storage::maintenance::lifecycle::ownership) grant: &'a mut MutationGrant,
}

impl EpochIo<'_> {
    pub(in crate::storage::maintenance::lifecycle::ownership) fn open(
        &mut self,
        path: &Path,
        kind: Kind,
        write: bool,
    ) -> Result<File, Error> {
        // Charge each new handle against the same grant, even when the
        // subsequent identity check declines to use it.
        fixed_epoch_open(path, kind, write, self.scratch, self.grant)
    }
}
