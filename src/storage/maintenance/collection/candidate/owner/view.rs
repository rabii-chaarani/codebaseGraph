use super::{PreparedCandidate, Work};

pub(crate) struct CandidateHotFrame<'a> {
    pub(in crate::storage::maintenance::collection::candidate) prepared: &'a PreparedCandidate,
}
impl PreparedCandidate {
    pub(crate) fn borrow_hot_frame(&self) -> CandidateHotFrame<'_> {
        CandidateHotFrame { prepared: self }
    }
    /// The scheduler must retain a pending one-shot confirmation through
    /// unrelated modern housekeeping. Legacy enrollment variants opt in here.
    pub(crate) fn requires_legacy_confirmation(&self) -> bool {
        let work = self.work.borrow();
        let selected = match &**work {
            Work::Scheduled { inner, .. } => &**inner,
            other => other,
        };
        match selected {
            Work::Legacy(work) => work.requires_legacy_confirmation(),
            Work::Generation(work) => work.requires_legacy_confirmation(),
            _ => false,
        }
    }
}
