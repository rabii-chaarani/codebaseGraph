use crate::storage::maintenance::inspection::validation::{
    scan_artifact, ArtifactEvents, ByteSource, CleanupMemory, JoinEvent, ReplayEvents,
    ValidationIssue,
};

impl<S: ByteSource + ?Sized> ByteSource for ArtifactEvents<'_, S> {
    fn len(&self) -> u64 {
        self.source.len()
    }
    fn read_at(&self, o: u64, b: &mut [u8]) -> Result<usize, ValidationIssue> {
        self.source.read_at(o, b)
    }
}
impl<S: ByteSource + ?Sized> ReplayEvents for ArtifactEvents<'_, S> {
    fn replay(
        &self,
        memory: &CleanupMemory,
        emit: &mut dyn FnMut(JoinEvent) -> Result<(), ValidationIssue>,
    ) -> Result<(), ValidationIssue> {
        scan_artifact(self.source, memory, emit).map(|_| ())
    }
}
