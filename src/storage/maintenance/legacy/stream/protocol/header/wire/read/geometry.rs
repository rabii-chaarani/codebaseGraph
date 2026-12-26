use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::stream::protocol::header::geometry::HEADER_BYTES;
use crate::storage::maintenance::legacy::stream::protocol::wire::checksum::checked;

pub(super) fn check(bytes: &[u8]) -> Result<(), FixedControlError> {
    if bytes.len() != HEADER_BYTES
        || &bytes[..8] != b"CGLEG001"
        || !checked(bytes)
        || bytes[10..16]
            .iter()
            .chain(bytes[1121..1128].iter())
            .chain(bytes[1785..1792].iter())
            .chain(bytes[1864..2016].iter())
            .any(|b| *b != 0)
    {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}
