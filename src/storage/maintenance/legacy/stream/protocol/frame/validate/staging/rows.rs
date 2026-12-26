use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::legacy::staging::StagingRowWitness;
use crate::storage::maintenance::legacy::stream::protocol::frame::validate::fixed;

pub(in crate::storage::maintenance::legacy::stream::protocol::frame::validate) fn rows(
    bytes: &[u8],
) -> Result<(), FixedControlError> {
    if bytes.is_empty() || !bytes.len().is_multiple_of(768) || bytes.len() > 3072 {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    for row in bytes.as_chunks::<768>().0.iter() {
        fixed(row, StagingRowWitness::decode)?;
    }
    Ok(())
}
