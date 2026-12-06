use super::super::payload::native_payload;
use super::super::prefix;
use super::PreparedAppend;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
use crate::storage::maintenance::legacy::generations_engine::{invalid, Job};
use crate::storage::maintenance::legacy::stream::LegacyStreamHeader;
use crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata;

pub(in super::super::super) fn prepare<'a>(
    metadata: &'a PreparedPrivateMetadata,
    job: &Job,
    version: LegacyClosedVersion,
    header: &LegacyStreamHeader,
    memory: &'a CleanupMemory,
) -> Result<PreparedAppend<'a>, FixedControlError> {
    let original = header.before_native_cohort()?;
    if !version.same_job_source(&original.source_version().ok_or_else(invalid)?) {
        return Err(invalid());
    }
    let prefix = prefix::committed(metadata, original, memory)?;
    let payload = native_payload(job, version, original, memory)?;
    Ok(PreparedAppend {
        payload,
        _prefix: prefix,
        original,
    })
}
