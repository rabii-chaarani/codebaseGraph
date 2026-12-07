#[cfg(unix)]
mod unix;

#[cfg(not(unix))]
use super::{Apply, CandidateReport, FixedControlError, MutationGrant};

#[cfg(not(unix))]
impl Apply<'_> {
    pub(super) fn fifo(
        &mut self,
        _grant: &mut MutationGrant,
        _report: &mut CandidateReport,
    ) -> Result<(), FixedControlError> {
        Err(Self::invalid())
    }
}
