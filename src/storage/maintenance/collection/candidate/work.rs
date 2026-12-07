use super::terminal::output::work::TerminalWork;
use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::collection::budget::MemoryBox;

pub(super) struct PreparedAppend {
    pub(super) offset: u64,
    pub(super) frame: [u8; 512],
}
pub(super) enum Work {
    Scheduled {
        metadata:
            MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
        update: MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate>,
        inner: MemoryBox<Work>,
    },
    Legacy(MemoryBox<crate::storage::maintenance::legacy::engine::LegacyWork>),
    Generation(
        MemoryBox<crate::storage::maintenance::collection::generation_engine::GenerationWork>,
    ),
    Backup(MemoryBox<crate::storage::maintenance::collection::backup::BackupWork>),
    Terminal(MemoryBox<TerminalWork>),
    WorkspaceRoot {
        terminal: Option<
            MemoryBox<crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace>,
        >,
        removal: MemoryBox<
            crate::storage::maintenance::lifecycle::workspace_gate::PreparedWorkspaceRemoval,
        >,
    },
    Metadata {
        prepared:
            MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedPrivateMetadata>,
        update: MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedControlUpdate>,
        append: Option<PreparedAppend>,
        reset: Option<u64>,
    },
    Leaf {
        ready: MemoryBox<crate::storage::maintenance::lifecycle::admission::PreparedCanonical>,
        leaf: crate::storage::maintenance::collection::journal::RetirementLeaf,
        stamp: FixedFileStamp,
        stream_stamp: FixedFileStamp,
        held_file: Option<std::fs::File>,
        payload_nonce: Option<[u8; 32]>,
        post_rename: Option<FixedFileStamp>,
        action: LeafAction,
    },
}
#[derive(Clone, Copy)]
pub(super) enum LeafAction {
    Detach,
    UnlinkPayload,
    UnlinkReceipt,
}
