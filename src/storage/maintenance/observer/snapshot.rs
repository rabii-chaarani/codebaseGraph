use crate::storage::inventory::measurement;
use crate::storage::maintenance::collection::scheduler::TargetBinding;
use {
    crate::storage::maintenance::collection::candidate::CandidateError,
    crate::storage::maintenance::collection::candidate::CandidateReport,
};

/// The fixed report is independent of the last driver attempt: preparation can
/// fail before any mutation is attempted, without relabelling older evidence.
#[derive(Clone, Copy, Default)]
pub(crate) struct ControllerObservation {
    pub(crate) report: CandidateReport,
    pub(in crate::storage::maintenance) binding: Option<TargetBinding>,
    pub(in crate::storage::maintenance) legacy_binding: bool,
    pub(in crate::storage::maintenance) measurement: Option<measurement::Measurement>,
    pub(crate) attempt_report: Option<CandidateReport>,
    pub(in crate::storage::maintenance) mutation_attempted_entries: Option<usize>,
    pub(crate) observed_at_unix_ms: Option<u64>,
    pub(crate) attempt_started_at_unix_ms: Option<u64>,
    pub(crate) attempt_finished_at_unix_ms: Option<u64>,
    pub(crate) error: Option<CandidateError>,
}
