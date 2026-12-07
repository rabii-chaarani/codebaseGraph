use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem, FixedFileStamp};
use crate::storage::maintenance::legacy::guard::invalid;

pub(super) fn read(
    present: bool,
    wire: &[u8],
) -> Result<Option<FixedFileStamp>, FixedControlError> {
    if present {
        return FixedFileStamp::decode_checkpoint(wire.try_into().unwrap()).map(Some);
    }
    if wire.iter().any(|byte| *byte != 0) {
        return Err(invalid(Problem::InvalidRecord));
    }
    Ok(None)
}
