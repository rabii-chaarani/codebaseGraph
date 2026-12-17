use super::*;

impl staged::Entries {
    pub(super) fn add(
        &mut self,
        writer: &mut staging_writer::StagingAccumulator,
        plan: &mut planned::Planned,
        scan: &scan::SourceScan,
        store: &ArtifactStore,
        index: usize,
        path: &str,
    ) -> Result<(), NativeError> {
        let transient = plan.transient[index].take();
        let partition = reload::load(scan, path, plan, store, transient.as_ref())?;
        let compact = partition.entry.clone().compact();
        self.materialized.insert(path.to_owned(), compact.clone());
        if plan.parsed.contains(path) {
            self.rebuilt.insert(path.to_owned(), compact);
        }
        let started = Instant::now();
        writer.add_partition(&partition);
        drop(transient);
        self.seconds += elapsed_seconds(started);
        if scan.input.progress {
            self.events
                .report("staged", index, plan.transient.len(), &partition.entry.path);
        }
        Ok(())
    }
}
