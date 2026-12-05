use super::AssociationTransportState;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::CleanupMemory;
use crate::storage::maintenance_legacy_stream::association::prepare::observed::Observed;

impl AssociationTransportState {
    pub(in crate::storage::maintenance_legacy_stream::association) fn new(
        observed: &Observed,
        context: [u8; 32],
        memory: &CleanupMemory,
    ) -> Result<Self, FixedControlError> {
        Ok(Self {
            source: observed.source,
            context,
            pending: None,
            checkpoint: None,
            completed: None,
            reset_complete: false,
            _floor: memory
                .reserve(std::mem::size_of::<Self>() + 8192)
                .map_err(FixedControlError::Resource)?,
        })
    }
}
