pub(crate) const FRAME_BYTES: usize = 1024;
pub(in crate::storage::maintenance::lifecycle::origin::workspace) type WorkspaceFrame =
    [u8; FRAME_BYTES];
