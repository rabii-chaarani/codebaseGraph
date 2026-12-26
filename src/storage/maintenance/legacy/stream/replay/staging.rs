mod visits;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::stream::replay::LegacyStreamReplay;
use {
    crate::storage::maintenance::legacy::staging::ReplayStagingCertificates,
    crate::storage::maintenance::legacy::staging::StagingIssue,
    crate::storage::maintenance::legacy::staging::StagingReplayEvent,
};

impl ReplayStagingCertificates for LegacyStreamReplay<'_> {
    fn replay(
        &self,
        emit: &mut dyn FnMut(StagingReplayEvent) -> Result<(), StagingIssue>,
    ) -> Result<(), StagingIssue> {
        if !self.state.identity.is_staging() {
            return Err(StagingIssue::Unknown);
        }
        let mut visits = visits::Visits::new(
            self.metadata,
            self.memory,
            self.state.identity.context,
            self.state.identity.source.digest(),
            emit,
        );
        let result = self.scan_committed(self.memory, &mut |offset, link, frame| {
            visits.accept(offset, link, frame)
        });
        if let Some(error) = visits.consumer_error {
            return Err(error);
        }
        result.map_err(staging_error)
    }
}

fn staging_error(e: FixedControlError) -> StagingIssue {
    match e {
        FixedControlError::Resource(e) => StagingIssue::Resource(e),
        FixedControlError::Io(e) => StagingIssue::Io(e.kind()),
        _ => StagingIssue::Unknown,
    }
}
