mod recheck;

use super::super::super::super::{replay_checked, ReplaySummary};
use super::super::super::repository::known_payload_count;
use super::{Association, ReplayStagingCertificates, StagingIssue};

impl<R: ReplayStagingCertificates + ?Sized> Association<'_, R> {
    pub(super) fn inventory(&self) -> Result<ReplaySummary, StagingIssue> {
        let known = known_payload_count(self.root, self.cancel)?;
        let summary = replay_checked(
            self.root,
            self.context,
            self.replay,
            self.memory,
            self.cancel,
            &mut |_| Ok(()),
        )?;
        if known == 0 || known != summary.payloads {
            return Err(StagingIssue::Unknown);
        }
        Ok(summary)
    }
}
