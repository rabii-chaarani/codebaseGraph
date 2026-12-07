//! Candidate preparation owns advisory data only. Publication of journal
//! metadata and mutation of payloads require distinct retained admission guards.
mod advance;
mod artifact;
mod bindings;
mod completion;
mod control;
mod errors;
mod finish;
mod key;
mod owner;
mod preparation;
mod report;
mod terminal;
mod work;

use terminal::output::prepare::prepare_terminal_output;
#[cfg(test)]
use terminal::path::{find_workspace_parent, workspace_parent};
#[cfg(all(test, target_os = "macos"))]
use terminal::workspace_has_child_receipts;
use terminal::{prepare_terminal_candidate, terminal_work_address};

use crate::storage::inventory::MaintenanceTarget;
#[cfg(test)]
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::admission::PreparedTargetBinding;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
pub(crate) use advance::advance_candidate;
#[cfg(test)]
use artifact::verify_stream;
use artifact::{prepare_artifact_candidate, stream_frame};
use bindings::{boxed_canonical, boxed_metadata};
pub(crate) use completion::{
    prepare_generation_completion, GenerationCohortDone, PreparedGenerationCompletion,
};
pub(crate) use control::idle_control_cursor;
#[cfg(test)]
use control::Control;
pub(crate) use errors::CandidateError;
use errors::{absent, admission, evidence, io, reference};
pub(crate) use finish::finish_candidate;
use key::encode_key;
pub(crate) use owner::{CandidateHotFrame, PreparedCandidate};
pub(crate) use preparation::{prepare_candidate_with_state, CandidatePreparationState};
use report::deferred;
pub(crate) use report::{candidate_reason, CandidateAdvance, CandidateReport, CandidateStatus};
use work::{LeafAction, PreparedAppend, Work};
use {
    crate::storage::locks, crate::storage::locks::FixedControlKind,
    crate::storage::locks::FixedFileStamp, crate::storage::locks::RootedDirectory,
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
    crate::storage::maintenance::collection::budget::MemoryReservation,
};

#[cfg(all(test, debug_assertions))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CandidateFault {
    AfterDetach,
    AfterPayloadUnlink,
    DuringPreparation,
}
#[cfg(all(test, debug_assertions))]
pub(crate) use fault::{arm_candidate_fault, arm_preparation_pause, CandidateFaultGuard};
#[cfg(all(test, debug_assertions))]
#[path = "candidate/tests/fault.rs"]
mod fault;
#[cfg(test)]
mod tests;

/// Membership in a durably completed rooted R4 cohort. Fields stay private to
/// the actual stream publisher/selector; decoding an association or certificate
/// independently cannot construct this token.
pub(crate) use crate::storage::maintenance::legacy::engine::LegacyStagingCohortLeaf;
