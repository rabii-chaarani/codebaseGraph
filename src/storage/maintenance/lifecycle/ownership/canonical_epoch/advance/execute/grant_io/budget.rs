use crate::storage::locks::{FixedControlError as Error, FixedControlProblem as Problem};

use super::super::super::super::super::REFERENCE_EPOCH_SIZE;
use super::super::CanonicalEpochFrame;
use super::super::EpochIo;

impl EpochIo<'_> {
    pub(in crate::storage::maintenance::lifecycle::ownership::canonical_epoch::advance::execute) fn check(
        &self,
        frame: &CanonicalEpochFrame<'_>,
    ) -> Result<(), Error> {
        self.grant.check()?;
        if self.read.as_slice().len() < REFERENCE_EPOCH_SIZE
            || frame.bytes.len() != 2 * REFERENCE_EPOCH_SIZE
        {
            return Err(Error::Invalid(Problem::BufferTooSmall));
        }
        Ok(())
    }
}
