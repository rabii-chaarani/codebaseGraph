use super::{candidate::GenerationStats, ManagedWriteSession};
use crate::error::NativeError;
use crate::storage::managed::reports::{ManagedCleanupReport, ManagedJanitorStage};

impl ManagedWriteSession {
    pub(crate) fn publish_with_stats<S: GenerationStats>(
        &mut self,
        graph_summary: &S,
    ) -> Result<String, NativeError> {
        let mut publication = self.publish_with_stats_typed(graph_summary)?;
        // Explicit historical adapter only: production publication waits for
        // native verification before genuine generation disposition is sealed.
        if let Err(error) = self.store.finalize_previous_retirement(
            self.base_generation
                .as_ref()
                .map(|active| active.generation_id.as_str()),
        ) {
            publication
                .janitor
                .issue(ManagedJanitorStage::PreviousRetirementMarker, error, true);
        }
        self.publication_report = Some(publication.janitor);
        Ok(publication.generation_id)
    }

    pub(crate) fn recover_and_gc(&self) -> Result<ManagedCleanupReport, NativeError> {
        self.store
            .cleanup_with_owned_writer_typed(self.writer_lease()?)?
            .janitor
            .into_legacy()
    }

    pub(crate) fn finish(mut self) {
        let _legacy_report = self.publication_report.take();
        self.finished = true;
        drop(self.writer_lease.take());
        // A final old-generation reader may have released its lease while this
        // writer still held publication ownership. Retry once after releasing it.
        let _ = self.store.cleanup();
    }

    pub(in crate::storage::managed) fn workspace_root(&self) -> &std::path::Path {
        self.workspace.as_ref().unwrap().root()
    }
}
