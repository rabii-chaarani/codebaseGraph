use super::super::super::Problem;
use super::{Error, Ledger};
use crate::storage::locks::{FixedControlKind as Kind, FixedFileStamp};
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::controls::verify_birth;
use std::fs::File;

pub(super) fn verify(ledger: &Ledger, index: usize, file: &File) -> Result<FixedFileStamp, Error> {
    let stamp = FixedFileStamp::capture(file, Kind::File)?;
    if index > ledger.index {
        return Err(Problem::Changed.into());
    }
    verify_birth(file, ledger.operation)?;
    if index < ledger.index && stamp.identity() != ledger.ids[index] {
        return Err(Problem::Changed.into());
    }
    Ok(stamp)
}
