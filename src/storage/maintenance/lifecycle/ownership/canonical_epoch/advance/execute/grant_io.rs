use std::fs::File;
use std::path::Path;

use crate::storage::locks::{
    FixedControlError as Error, FixedControlKind as Kind, FixedControlScratch,
};
use {
    crate::storage::maintenance::collection::budget::MutationGrant,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

use super::super::super::io::fixed_epoch_open;

mod budget;

pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::advance) struct EpochIo<
    'a,
> {
    pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::advance) read:
        &'a mut ReservedBytes,
    pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::advance) scratch:
        &'a mut FixedControlScratch,
    pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::advance) grant:
        &'a mut MutationGrant,
}

impl EpochIo<'_> {
    pub(super) fn open(&mut self, path: &Path, kind: Kind, write: bool) -> Result<File, Error> {
        // Charge each new handle against the same grant, even when the
        // subsequent identity check declines to use it.
        fixed_epoch_open(path, kind, write, self.scratch, self.grant)
    }
}
