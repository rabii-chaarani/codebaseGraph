use super::super::super::super::{admission, CandidateError};
use super::super::Role;
use crate::storage::maintenance::lifecycle::admission::{prepare_canonical, RootOriginBinding};

impl Role<'_> {
    #[inline(never)]
    pub(super) fn origin(&self) -> Result<RootOriginBinding, CandidateError> {
        Ok(prepare_canonical(
            self.request.target,
            self.domain,
            self.expected,
            self.request.memory,
        )
        .map_err(admission)?
        .origin_scope())
    }
}
