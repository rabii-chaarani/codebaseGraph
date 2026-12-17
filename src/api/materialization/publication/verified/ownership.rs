use super::*;
impl NativeVerifiedGeneration<'_> {
    pub(crate) fn layout(&self) -> &ManagedLayout {
        self.store.layout()
    }
    pub(crate) fn writer(&self) -> &crate::storage::locks::WriterLease {
        self.session
            .writer_lease()
            .expect("verified publication retains its actual writer")
    }
}
