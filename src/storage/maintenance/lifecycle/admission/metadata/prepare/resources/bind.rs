mod build;
mod configuration;
mod domain;
mod verify;

use super::super::{
    AdmissionError, CleanupMemory, MaintenanceTarget, PreparedPrivateMetadata, RootOriginBinding,
};
use super::Initial;

impl Initial {
    pub(in crate::storage::maintenance::lifecycle::admission::metadata::prepare) fn new(
        target: &MaintenanceTarget,
        origin: &RootOriginBinding,
        memory: &CleanupMemory,
    ) -> Result<Self, AdmissionError> {
        let binding = configuration::binding(memory, target)?;
        let floor = memory
            .reserve(256 * 1024 + std::mem::size_of::<PreparedPrivateMetadata>())
            .map_err(AdmissionError::Resource)?;
        let domain = domain::from_binding(&binding)?;
        let mut scratch = build::private_metadata_scratch(memory)?;
        let mut read = build::read_buffer(memory)?;
        let epoch = build::private_metadata_epoch(&domain, memory, &mut read, &mut scratch)?;
        verify::epoch(&epoch, origin)?;
        Ok(Self {
            binding,
            floor,
            domain,
            scratch,
            read,
            epoch,
        })
    }
}
