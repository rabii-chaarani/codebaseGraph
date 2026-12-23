use super::StagingResult;
use crate::storage::maintenance::lifecycle::controls::StagingParent;

impl StagingResult {
    pub(in crate::staging_writer) fn after_copy(
        &self,
        generated: bool,
    ) -> Option<impl FnMut(usize) + '_> {
        if !generated || !self.distinct_inputs() {
            return None;
        }
        let parent = StagingParent::pin(crate::db_writer::phase_parent_run()?).ok()?;
        Some(move |index: usize| {
            if let Some(Some(input)) = self.inputs.get(index) {
                // Best effort. Terminal collection owns any residue.
                let _ = input.retire(&parent);
            }
        })
    }

    // A missing token may identify a later overwrite of an earlier chunk.
    // Keep the entire set if any input lacks exclusive producer evidence.
    fn distinct_inputs(&self) -> bool {
        let mut names = std::collections::BTreeSet::new();
        self.inputs
            .iter()
            .all(|input| input.as_ref().is_some_and(|i| names.insert(i.name())))
    }
}
