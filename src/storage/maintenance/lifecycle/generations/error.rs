use crate::error::NativeError;
use crate::storage::locks::FixedControlProblem;
use crate::storage::maintenance::lifecycle::admission::AdmissionError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GenerationError {
    Io(std::io::ErrorKind),
    Unknown,
    Changed,
    Busy,
    Cancelled,
    ResourceLimit,
}
pub(super) fn generation_error(error: NativeError) -> GenerationError {
    match error {
        NativeError::Io(error) => GenerationError::Io(error.kind()),
        _ => GenerationError::Unknown,
    }
}
pub(super) fn generation_admission(error: AdmissionError) -> GenerationError {
    match error {
        AdmissionError::Io(error) => GenerationError::Io(error.kind()),
        AdmissionError::Resource(_) => GenerationError::ResourceLimit,
        AdmissionError::Invalid(FixedControlProblem::Busy) => GenerationError::Busy,
        _ => GenerationError::Changed,
    }
}
