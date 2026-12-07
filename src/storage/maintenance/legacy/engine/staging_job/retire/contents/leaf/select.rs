mod present;

use super::super::super::super::super::staging;
use super::super::super::super::errors::staging_error;
use super::super::stream;
use super::FixedControlError;
use crate::storage::locks::RootedDirectory;
use staging::{
    ReplayStagingCertificates, StagingIssue, StagingPayloadCertificate, StagingReplayEvent,
};

pub(in crate::storage::maintenance::legacy::engine::staging_job::retire::contents) fn first_remaining(
    replay: &stream::LegacyStreamReplay<'_>,
    root: &RootedDirectory,
    cancel: &dyn Fn() -> bool,
) -> Result<Option<StagingPayloadCertificate>, FixedControlError> {
    let mut first = None;
    replay
        .replay(&mut |event| {
            if cancel() {
                return Err(StagingIssue::Cancelled);
            }
            if let StagingReplayEvent::Payload(certificate) = event {
                if present::still_present(root, &certificate)? && first.is_none() {
                    first = Some(certificate);
                }
            }
            Ok(())
        })
        .map_err(staging_error)?;
    Ok(first)
}
