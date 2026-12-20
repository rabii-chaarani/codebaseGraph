use std::fs::File;
use std::path::Path;

use crate::storage::{locks, maintenance::collection::budget};

use super::super::canonical_epoch::io::fixed_epoch_open;

mod api;
mod transition;

struct LocalIo<'a> {
    read: &'a mut budget::ReservedBytes,
    scratch: &'a mut locks::FixedControlScratch,
    grant: &'a mut budget::MutationGrant,
}

impl LocalIo<'_> {
    fn open(
        &mut self,
        path: &Path,
        kind: locks::FixedControlKind,
        write: bool,
    ) -> Result<File, locks::FixedControlError> {
        fixed_epoch_open(path, kind, write, self.scratch, self.grant)
    }
}
