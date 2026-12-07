mod budget;

use super::{CleanupMemory, Input, MemoryBox, PreparedPrivateMetadata, RootOriginBinding};
use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::lifecycle::controls::RecoveryStep;

impl<'a> Input<'a> {
    pub(in crate::storage::maintenance::legacy::stream::step::prepare) fn check(
        metadata: MemoryBox<PreparedPrivateMetadata>,
        scope: &'a RootOriginBinding,
        memory: &'a CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
        if metadata.origin_scope() != *scope {
            return Err(invalid());
        }
        let floor = budget::reserve(memory)?;
        let before = metadata.committed().ok_or_else(invalid)?;
        if !matches!(metadata.recovery(), RecoveryStep::Committed(_)) {
            return Err(invalid());
        }
        Ok(Self {
            metadata,
            scope,
            before,
            floor,
            memory,
        })
    }
}
