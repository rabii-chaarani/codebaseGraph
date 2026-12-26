use super::{Error, LegacyStagingEnrollmentAuthority, PreparedStagingLeaf};
use crate::storage::locks::FixedControlProblem;
use crate::storage::maintenance::legacy::guard::LegacyPhase;

impl PreparedStagingLeaf {
    pub(super) fn check_authority(
        &self,
        authority: &LegacyStagingEnrollmentAuthority<'_>,
    ) -> Result<(), Error> {
        let actual = authority.closed_version();
        if actual.phase() != LegacyPhase::Retiring
            || !actual.same_job_source(&self.current)
            || !actual.same_job_source(&self.original)
            || authority.staging_directory().identity() != self.association.root
        {
            return Err(Error::Invalid(FixedControlProblem::Changed));
        }
        Ok(())
    }
}
