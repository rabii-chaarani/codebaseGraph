use super::{CandidateError, OriginFacts};
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;

pub(super) fn check(origin: &OriginFacts, scope: RootOriginBinding) -> Result<(), CandidateError> {
    if origin.scope.root != scope.root
        || origin.scope.coordination != scope.coordination
        || origin.scope.cohort != scope.cohort
        || origin.scope.publication_binding != scope.publication_binding
        || origin.scope.incarnation != scope.incarnation
    {
        return Err(CandidateError::Stale);
    }
    Ok(())
}
