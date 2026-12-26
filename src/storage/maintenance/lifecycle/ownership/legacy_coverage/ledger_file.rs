use crate::storage::locks::FixedControlProblem as Problem;
mod read;

use super::ledger::Ledger;
use crate::storage::locks::{FixedControlError as Error, FixedFileStamp, RootedDirectory};
use std::fs::File;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::BYTES,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::LEDGER,
};

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) struct LedgerState {
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) ledger: Ledger,
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) file: File,
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) bytes: [u8; BYTES],
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) stamp:
        FixedFileStamp,
}

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) fn load(
    root: &RootedDirectory,
    read: &mut [u8; 4096],
) -> Result<Option<LedgerState>, Error> {
    let Some(file) = crate::storage::maintenance::missing_as_none(root.open_readonly_file(LEDGER))?
    else {
        return Ok(None);
    };
    read::state(file, read).map(Some)
}
