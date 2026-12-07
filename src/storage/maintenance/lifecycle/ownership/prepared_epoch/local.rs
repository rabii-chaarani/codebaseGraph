use std::fs::File;
use std::path::Path;

use crate::storage::locks::{
    FixedControlError as Error, FixedControlKind as Kind, FixedControlScratch,
};
use {
    crate::storage::maintenance::collection::budget::MutationGrant,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

use super::super::canonical_epoch::io::fixed_epoch_open;

mod api;
mod transition;

struct LocalIo<'a> {
    read: &'a mut ReservedBytes,
    scratch: &'a mut FixedControlScratch,
    grant: &'a mut MutationGrant,
}

impl LocalIo<'_> {
    fn open(&mut self, path: &Path, kind: Kind, write: bool) -> Result<File, Error> {
        fixed_epoch_open(path, kind, write, self.scratch, self.grant)
    }
}
