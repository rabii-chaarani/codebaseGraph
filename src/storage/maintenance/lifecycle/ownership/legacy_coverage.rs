//! Bounded preparation and guarded writes for an administratively enrolled domain.
mod advance;
mod binding;
mod control_image;
mod controls;
mod errors;
mod images;
mod ledger;
mod ledger_file;
mod names;
mod observation;
mod prepare;

pub(crate) use self::prepare::prepare_legacy_coverage;

use self::ledger::Ledger;
use {
    crate::storage::locks::FixedFileStamp,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

const LEDGER: &[u8] = b".legacy-coverage";
const BYTES: usize = 1024;
const COUNT: usize = 20;

enum Step {
    Seed,
    Create,
    Fill(FixedFileStamp),
    Acknowledge(FixedFileStamp),
    Done(FixedFileStamp),
}
pub(crate) struct PreparedLegacyCoverage {
    ledger: Ledger,
    expected: Option<([u8; BYTES], FixedFileStamp)>,
    next: [u8; BYTES],
    image: ReservedBytes,
    len: usize,
    step: Step,
    _floor: MemoryReservation,
}

#[cfg(test)]
mod tests;
