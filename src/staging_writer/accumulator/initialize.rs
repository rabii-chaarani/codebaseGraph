use super::*;
impl StagingAccumulator {
    #[cfg(test)]
    pub(crate) fn new(staging_dir: &str) -> Self {
        match Self::with_chunk_limit(staging_dir, DEFAULT_SPILL_CHUNK_BYTES) {
            Ok(accumulator) => accumulator,
            Err(error) => Self::failed(staging_dir, DEFAULT_SPILL_CHUNK_BYTES, error),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_chunk_limit(
        staging_dir: &str,
        chunk_limit: usize,
    ) -> Result<Self, NativeError> {
        Self::with_limits(staging_dir, chunk_limit, chunk_limit)
    }

    pub(crate) fn with_limits(
        staging_dir: &str,
        chunk_limit: usize,
        output_chunk_limit: usize,
    ) -> Result<Self, NativeError> {
        let staging_dir = PathBuf::from(staging_dir);
        let legacy_staging =
            crate::storage::maintenance::legacy::guard::before_staging_producer(&staging_dir)?
                .map(std::sync::Arc::new);
        let sequence = RUN_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let run_root = staging_dir.join(format!(".runs-{}-{sequence}", std::process::id()));
        let metrics = SpillMetrics::default();
        let raw_records = SortedSpool::new(&run_root, "staged", chunk_limit, metrics.clone())?;
        let mut run_workspace = RunWorkspace::new(run_root);
        run_workspace.defer_disposal |= legacy_staging.is_some();
        Ok(Self {
            staging_dir,
            run_workspace,
            chunk_limit,
            output_chunk_limit,
            raw_records: Some(raw_records),
            next_source_order: 0,
            pending_error: None,
            relation_constraints: RelationConstraints::from_declared_schema(),
            metrics,
            legacy_staging,
        })
    }

    #[cfg(test)]
    fn failed(staging_dir: &str, chunk_limit: usize, error: NativeError) -> Self {
        let staging_dir = PathBuf::from(staging_dir);
        let sequence = RUN_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        Self {
            run_workspace: RunWorkspace {
                path: staging_dir.join(format!(".runs-{}-{sequence}", std::process::id())),
                // Failed initialization created no outputs to own or remove.
                defer_disposal: true,
            },
            staging_dir,
            chunk_limit,
            output_chunk_limit: chunk_limit,
            raw_records: None,
            next_source_order: 0,
            pending_error: Some(error),
            relation_constraints: RelationConstraints::from_declared_schema(),
            metrics: SpillMetrics::default(),
            legacy_staging: None,
        }
    }
}
