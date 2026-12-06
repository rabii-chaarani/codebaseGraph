use super::Problem;
use super::{Error, File, FixedFileStamp, Ledger, LedgerState, BYTES};
use crate::storage::locks::FixedControlKind as Kind;
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::control_image::bounded_image;

pub(super) fn state(file: File, read: &mut [u8; 4096]) -> Result<LedgerState, Error> {
    let stamp = FixedFileStamp::capture(&file, Kind::File)?;
    if bounded_image(&file, read)? != BYTES {
        return Err(Problem::Changed.into());
    }
    let bytes = read[..BYTES].try_into().unwrap();
    let ledger = Ledger::decode(&bytes)?;
    Ok(LedgerState {
        ledger,
        file,
        bytes,
        stamp,
    })
}
