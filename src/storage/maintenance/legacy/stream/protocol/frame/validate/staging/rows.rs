use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::staging::StagingRowWitness;
use crate::storage::maintenance::legacy::stream::protocol::frame::validate::fixed;

pub(in crate::storage::maintenance::legacy::stream::protocol::frame::validate) fn rows(
    bytes: &[u8],
) -> Result<(), FixedControlError> {
    if bytes.is_empty() || bytes.len() % 768 != 0 || bytes.len() > 3072 {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    for row in bytes.chunks_exact(768) {
        fixed(row, StagingRowWitness::decode)?;
    }
    Ok(())
}
