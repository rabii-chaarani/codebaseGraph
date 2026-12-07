use super::super::super::{
    CandidateError, CandidateReport, CleanupMemory, MemoryBox, PreparedCandidate, Work,
};
use super::super::request::Request;
use super::{reserve, Ready};
use std::cell::RefCell;

impl Ready {
    pub(in crate::storage::maintenance::collection::candidate::preparation) fn reserve(
        request: &Request<'_>,
    ) -> Result<Self, CandidateError> {
        let floor = reserve::reserve_preparation(request.target, request.memory)?;
        let retained = reserve::duplicate_target_binding_boxed(request.binding, request.memory)?;
        Ok(Self { retained, floor })
    }

    pub(in crate::storage::maintenance::collection::candidate::preparation) fn package(
        self,
        work: Work,
        report: CandidateReport,
        memory: &CleanupMemory,
    ) -> Result<PreparedCandidate, CandidateError> {
        Ok(PreparedCandidate {
            _binding: self.retained,
            work: RefCell::new(
                MemoryBox::new(work, memory).map_err(|_| CandidateError::ResourceLimit)?,
            ),
            report,
            _floor: self.floor,
        })
    }
}
