use super::{ConfigField, ConfigProjection, FixedFileStamp, ScalarProjection};
use crate::storage::{
    maintenance_budget::{CleanupMemory, ReservedBytes},
    maintenance_projection::{
        decode::decode_projected_string, fingerprint::require_fingerprint, ProjectionFailure,
    },
};
use std::fs::File;

impl ConfigProjection {
    pub(crate) fn field(&self, field: ConfigField) -> ScalarProjection {
        self.fields[field.index()]
    }
    pub(crate) fn source(&self) -> &FixedFileStamp {
        &self.source
    }
    pub(crate) fn string(
        &self,
        file: &File,
        field: ConfigField,
        memory: &CleanupMemory,
    ) -> Result<Option<ReservedBytes>, ProjectionFailure> {
        match self.field(field) {
            ScalarProjection::Missing | ScalarProjection::Null => Ok(None),
            ScalarProjection::String(span) => {
                require_fingerprint(file, memory, &self.fingerprint)?;
                let decoded = decode_projected_string(file, &self.source, span, memory)?;
                require_fingerprint(file, memory, &self.fingerprint)?;
                Ok(Some(decoded))
            }
            _ => Err(ProjectionFailure::InvalidString),
        }
    }
}
