mod creators;
mod decode;
mod disposition;
mod encode;
mod phase;
mod terminal;

pub(in super::super) use creators::WorkspaceMetadataCreator;
pub(crate) use disposition::WorkspaceDisposition;
pub(crate) use phase::WorkspacePhase;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WorkspaceControl {
    pub(crate) phase: WorkspacePhase,
    pub(crate) disposition: WorkspaceDisposition,
    pub(crate) source_epoch: u64,
    pub(crate) admission_epoch: u64,
    pub(crate) child_generation: u64,
    pub(crate) registered: u64,
    pub(crate) closed: u64,
    pub(crate) sealed_source: u64,
    pub(in super::super) metadata_seal: [u8; 32],
    pub(in super::super) metadata_creators: [Option<WorkspaceMetadataCreator>; 3],
}

impl WorkspaceControl {
    pub(crate) fn building() -> Self {
        // The factory publishes this state before admitting children or
        // recording metadata evidence, so its counts and epochs start at zero.
        Self {
            phase: WorkspacePhase::Building,
            disposition: WorkspaceDisposition::None,
            source_epoch: 0,
            admission_epoch: 0,
            child_generation: 0,
            registered: 0,
            closed: 0,
            sealed_source: 0,
            metadata_seal: [0; 32],
            metadata_creators: [None; 3],
        }
    }
}
