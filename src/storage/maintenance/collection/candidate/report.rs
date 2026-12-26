mod reason;
pub(crate) use reason::candidate_reason;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct CandidateReport {
    pub(crate) pending: bool,
    pub(crate) deferred: bool,
    pub(crate) unknown: bool,
    pub(crate) observations_complete: bool,
    pub(crate) checked_categories: u8,
    pub(crate) inspected_entries: u64,
    pub(crate) mutated_entries: u64,
    pub(crate) reclaimed_entries: u64,
    /// Logical length of reclaimed regular files; never an allocated-byte claim.
    pub(crate) reclaimed_bytes: u64,
    pub(crate) reclaimed_allocated_bytes: Option<u64>,
    pub(crate) reasons: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CandidateStatus {
    Complete,
    Pending,
    Deferred,
    NeedsDisposal,
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct CandidateAdvance {
    pub(crate) status: CandidateStatus,
    pub(crate) report: CandidateReport,
}
pub(super) fn deferred(report: &mut CandidateReport, bit: u8) {
    report.pending = true;
    report.deferred = true;
    report.reasons |= 1u64 << bit;
}
