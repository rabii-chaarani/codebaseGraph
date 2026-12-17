use super::*;

use super::planned::Planned;
use crate::execution::parallel::PartitionBuildResult;
pub(super) fn plan(
    scan: &scan::SourceScan,
    paths: &[String],
    store: &ArtifactStore,
    events: &mut progress::Progress,
) -> Result<Planned, NativeError> {
    let mut plan = Planned {
        transient: slots(paths.len())?,
        ..Default::default()
    };
    let stats = build_execution_plan(scan, paths, store, |index, result| {
        if scan.input.progress {
            events.report("parsed", index, paths.len(), &result.partition.entry.path);
        }
        plan.record(index, result);
        Ok(())
    })?;
    plan.high_water = stats.high_water_bytes;
    Ok(plan)
}
pub(super) fn slots(
    materialization_total: usize,
) -> Result<Vec<Option<crate::artifact_store::TransientPartition>>, NativeError> {
    let mut transient_partitions = Vec::new();
    transient_partitions
        .try_reserve_exact(materialization_total)
        .map_err(|error| {
            NativeError::Io(std::io::Error::other(format!(
                "failed to reserve transient artifact slots: {error}"
            )))
        })?;
    transient_partitions.resize_with(materialization_total, || None);
    Ok(transient_partitions)
}
impl Planned {
    fn record(&mut self, index: usize, result: PartitionBuildResult) {
        self.parse_seconds += result.parse_seconds;
        self.graph_build_seconds += result.graph_build_seconds;
        self.diagnostics.extend(result.diagnostics);
        if result.reused_artifact {
            self.reused += 1;
        } else {
            self.rebuilt += 1;
            self.parsed.insert(result.partition.entry.path.clone());
        }
        if let Some(transient) = result.transient {
            self.transient[index] = Some(transient);
        }
        self.entries.insert(
            result.partition.entry.path.clone(),
            result.partition.entry.compact(),
        );
    }
}
