//! Historical native cohorts. A sealed full association is retained verbatim
//! until actual source completion; no decoded bytes construct producer origin.
use crate::storage::maintenance::collection::candidate::CandidateReport;
#[cfg(test)]
use crate::storage::maintenance::legacy::bootstrap::LegacyClosedVersion;
#[cfg(test)]
use crate::storage::maintenance::legacy::stream::LegacyStreamHeader;
use std::fs::File;
use std::path::PathBuf;
use {
    crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem,
    crate::storage::locks::FixedFileStamp, crate::storage::locks::FixedLockedFile,
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};
use {
    crate::storage::maintenance::legacy::association::LegacyAssociation,
    crate::storage::maintenance::legacy::association::SelectedBackupAssociationState,
};
use {
    crate::storage::maintenance::legacy::bootstrap::AcceptedLegacyRootCohort,
    crate::storage::maintenance::legacy::bootstrap::LegacySourceOwner,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};
use {
    crate::storage::maintenance::legacy::stream::CommittedLegacyStreamStep,
    crate::storage::maintenance::legacy::stream::PreparedLegacyStreamStep,
};
use {
    crate::storage::maintenance::lifecycle::admission,
    crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate,
    crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata,
};

mod actions;
mod advisory;
mod control;
mod custody;
mod effect;
#[cfg(test)]
use effect::leaf::cache::open_cache_under_guard;
mod member;
mod plan;
mod recognition;
mod selection;
mod work;

#[cfg(test)]
use crate::storage::{locks, locks::RootedDirectory};
use actions::MetadataAction;
use advisory::select_generation_name;
pub(crate) use control::codec::{is_native_payload, native_payload_mode};
use control::update::control_update;
use control::Control;
pub(crate) use effect::finish::finish_work;
use effect::guard::lease;
use member::current::check_current_facts;
use member::names::{key_name, leaf_name};
use member::optional::optional_file;
use member::runs::managed_runs_empty;
pub(crate) use plan::cohort::prepare_root_cohort_boxed;
use plan::cohort::root_cohort_control_exists;
pub(crate) use plan::entry::prepare_work;
use plan::transition::prepare_transition;
#[cfg(test)]
use recognition::search::recognize_search;
use recognition::{hash, recognize_leaf};
#[cfg(test)]
use selection::authority::observation::source::scope::scope_box;
use work::work;

const INSPECT: u8 = 0;
const UNLINK: u8 = 1;
const ROOT: u8 = 2;
const FINISH: u8 = 3;
const RESET: u8 = 4;
const CACHE: u16 = 100;
const NAMES: [&[u8]; 14] = [
    b"graph.ldb",
    b"manifest.json",
    b"metadata.json",
    b"READY",
    b"graph.ldb.wal",
    b"graph.ldb.tmp",
    b"graph.ldb.search.meta.json",
    b"graph.ldb.search.lexicon.bin",
    b"graph.ldb.search.postings.bin",
    b"graph.ldb.search.doc_lengths.bin",
    b"graph.ldb.search.documents.bin",
    b"graph.ldb.search.document_offsets.bin",
    b"retired.json",
    b".generation-legacy-final",
];
fn invalid() -> FixedControlError {
    FixedControlError::Invalid(FixedControlProblem::Changed)
}
fn boxed<T>(value: T, memory: &CleanupMemory) -> Result<MemoryBox<T>, FixedControlError> {
    MemoryBox::new(value, memory).map_err(FixedControlError::Resource)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LegacyNativeScope {
    ManagedGeneration,
    DefaultDirect,
}
impl LegacyNativeScope {
    fn is_direct(self) -> bool {
        self == Self::DefaultDirect
    }
}
/// Preparation state held by the worker between mutation permits.
/// The parked job can retain the verified database and manifest handles.
#[derive(Default)]
pub(crate) struct LegacyNativePreparationState {
    job: Option<MemoryBox<Job>>,
    association: SelectedBackupAssociationState,
}
struct Job {
    mode: LegacyNativeScope,
    scope: MemoryBox<PreparedLegacyScope>,
    owner: Option<LegacySourceOwner>,
    cohort: Option<MemoryBox<AcceptedLegacyRootCohort>>,
    automatic: Option<
        MemoryBox<crate::storage::maintenance::lifecycle::ownership::PreparedAutomaticDirect>,
    >,
    member: PathBuf,
    storage: PathBuf,
    member_name: [u8; 128],
    member_len: u8,
    proof: Option<(LegacyAssociation, File, File)>,
    current: Option<FixedFileStamp>,
}
enum Action {
    Recover,
    Enroll,
    Association(MemoryBox<PreparedLegacyStreamStep>),
    Retire,
    Custody(MemoryBox<PreparedLegacyStreamStep>),
    Metadata(MemoryBox<MetadataAction>),
    Leaf(MemoryBox<LeafAction>),
    Root(MemoryBox<RootAction>),
    Finish,
    Complete,
}
struct LeafAction {
    metadata: MemoryBox<PreparedPrivateMetadata>,
    update: MemoryBox<PreparedControlUpdate>,
    control: Control,
    name: Vec<u8>,
    file: Option<File>,
    invalidation: Option<MemoryBox<admission::PreparedScopedInvalidation>>,
}
struct RootAction {
    metadata: MemoryBox<PreparedPrivateMetadata>,
    update: MemoryBox<PreparedControlUpdate>,
    controls: [Option<ControlLeaf>; 5],
    held: [Option<FixedLockedFile>; 5],
}
pub(crate) struct LegacyNativeWork {
    job: Option<MemoryBox<Job>>,
    action: Action,
    memory: CleanupMemory,
    committed: Option<CommittedLegacyStreamStep>,
    report: CandidateReport,
    done: bool,
}
struct ControlLeaf {
    name: Vec<u8>,
    stamp: FixedFileStamp,
    file: Option<File>,
}
#[cfg(test)]
mod tests;
