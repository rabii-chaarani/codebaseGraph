use crate::storage::locks::FixedControlProblem;
use crate::storage::maintenance_admission::AdmissionError;

pub(super) fn admission_invalid() -> AdmissionError {
    AdmissionError::Invalid(FixedControlProblem::Changed)
}
