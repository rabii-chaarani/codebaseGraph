use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_admission::{PreparedPrivateMetadata, RootOriginBinding};
use crate::storage::maintenance_candidate::idle_control_cursor;
use crate::storage::maintenance_legacy_stream::{
    protocol::header::record::LegacyStreamHeader, source::StreamSource,
};

pub(super) fn current(
    metadata: &PreparedPrivateMetadata,
    scope: &RootOriginBinding,
    mut source: StreamSource,
    header: Option<&LegacyStreamHeader>,
    backup: bool,
) -> Result<StreamSource, FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    let Some(header) = header else {
        return idle_control_cursor(metadata.payload().ok_or_else(invalid)?, *scope)
            .map_err(|_| invalid())?
            .map(|_| source)
            .ok_or_else(invalid);
    };
    if let (StreamSource::Closed(original), StreamSource::Closed(actual)) =
        (header.identity.source, source)
    {
        if !actual.same_job_source(&original) {
            return Err(invalid());
        }
        source = StreamSource::Closed(original);
    }
    if header.identity.source.digest() != source.digest() || backup != (header.identity.is_backup())
    {
        return Err(invalid());
    }
    Ok(source)
}
