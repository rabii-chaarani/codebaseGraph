use super::super::super::CandidateAdvance;
use super::record;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::candidate::{
    CandidateError, CandidateReport, CandidateStatus,
};

pub(in crate::storage::maintenance::collection::candidate::advance) fn deferred(
    report: CandidateReport,
) -> CandidateAdvance {
    CandidateAdvance {
        status: CandidateStatus::Deferred,
        report,
    }
}

fn status(report: CandidateReport, needs_disposal: bool) -> CandidateStatus {
    if needs_disposal {
        CandidateStatus::NeedsDisposal
    } else if report.deferred {
        CandidateStatus::Deferred
    } else if report.pending {
        CandidateStatus::Pending
    } else {
        CandidateStatus::Complete
    }
}

pub(in crate::storage::maintenance::collection::candidate::advance) fn finish(
    result: Result<(), FixedControlError>,
    mut report: CandidateReport,
    needs_disposal: bool,
) -> Result<CandidateAdvance, CandidateError> {
    record(result, &mut report)?;
    Ok(CandidateAdvance {
        status: status(report, needs_disposal),
        report,
    })
}
