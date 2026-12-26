use super::{FileIdentity, WorkspaceOriginFacts, WorkspaceOriginPhase, WorkspaceOutputBinding};

impl WorkspaceOriginFacts {
    pub(in crate::storage::maintenance::lifecycle::origin) fn bound(
        binding: WorkspaceOutputBinding,
        receipt: FileIdentity,
    ) -> Self {
        Self {
            directory: false,
            control: false,
            fifo: false,
            intended_name: [0; 255],
            intended_name_len: 0,
            binding,
            receipt,
            phase: WorkspaceOriginPhase::Bound,
            byte_len: 0,
            payload_sha256: [0; 32],
        }
    }

    pub(in crate::storage::maintenance::lifecycle::origin::workspace) fn completed(
        mut self,
        byte_len: u64,
        payload_sha256: [u8; 32],
    ) -> Self {
        self.phase = WorkspaceOriginPhase::Complete;
        self.byte_len = byte_len;
        self.payload_sha256 = payload_sha256;
        self
    }
}
