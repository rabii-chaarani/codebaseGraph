mod status;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::candidate::{CandidateError, CandidateReport};
use std::io::ErrorKind;

pub(super) use status::{deferred, finish};

fn record(
    result: Result<(), FixedControlError>,
    report: &mut CandidateReport,
) -> Result<(), CandidateError> {
    match result {
        Ok(()) => {}
        Err(
            FixedControlError::Grant(_) | FixedControlError::Invalid(FixedControlProblem::Busy),
        ) => super::super::deferred(report, 2),
        Err(FixedControlError::Invalid(_)) => super::super::deferred(report, 5),
        Err(FixedControlError::Resource(_)) => return Err(CandidateError::ResourceLimit),
        Err(FixedControlError::Io(error)) => {
            let reason = if error.kind() == ErrorKind::PermissionDenied {
                8
            } else {
                12
            };
            super::super::deferred(report, reason);
        }
    }
    Ok(())
}
