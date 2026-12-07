use super::{Account, Chunks, CleanupMemory, Replay, RootedDirectory};

impl<'a> Replay<'a> {
    pub(in crate::storage::maintenance::legacy::staging::replay::access) fn new(
        root: &'a RootedDirectory,
        context: [u8; 32],
        memory: &'a CleanupMemory,
    ) -> Self {
        Self {
            root,
            context,
            memory,
            account: Account::new(),
            active: None,
            chunks: Chunks::default(),
        }
    }
}
