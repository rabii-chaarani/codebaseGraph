use crate::storage::maintenance::lifecycle::generations::error::GenerationError;

pub(super) type CandidateSink<'a> = dyn FnMut(&[u8]) -> Result<(), GenerationError> + 'a;

#[derive(Clone, Copy)]
pub(super) enum Stop {
    Cancelled,
    ResourceLimit,
}

impl From<Stop> for GenerationError {
    fn from(error: Stop) -> Self {
        match error {
            Stop::Cancelled => Self::Cancelled,
            Stop::ResourceLimit => Self::ResourceLimit,
        }
    }
}

pub(super) enum CandidateFailure {
    Unavailable,
    Stop(Stop),
}

pub(super) fn publish(sink: &mut CandidateSink<'_>, id: &[u8]) -> Result<(), CandidateFailure> {
    sink(id).map_err(|error| match error {
        GenerationError::Cancelled => CandidateFailure::Stop(Stop::Cancelled),
        GenerationError::ResourceLimit => CandidateFailure::Stop(Stop::ResourceLimit),
        _ => CandidateFailure::Unavailable,
    })
}
