use super::*;

use super::staged::{Entries, Staged};
pub(super) fn run(
    scan: &mut scan::SourceScan,
    chunk: usize,
    timings: &mut BTreeMap<String, f64>,
) -> Result<Staged, Failure> {
    let request = &scan.input;
    let store = ArtifactStore::new(request.resolved_artifact_root());
    let mut writer =
        staging_writer::StagingAccumulator::with_limits(&request.staging_dir, chunk, chunk)
            .map_err(failure::staging)?;
    let paths = scan.supported.keys().cloned().collect::<Vec<_>>();
    let mut entries = Entries::default();
    let mut plan = collect::plan(scan, &paths, &store, &mut entries.events)?;
    timings.insert("parse_seconds".into(), plan.parse_seconds);
    timings.insert("graph_build_seconds".into(), plan.graph_build_seconds);
    scan.diagnostics.append(&mut plan.diagnostics);

    for (index, path) in paths.iter().enumerate() {
        entries.add(&mut writer, &mut plan, scan, &store, index, path)?;
    }
    finish(writer, entries, timings, plan).map_err(failure::staging)
}
fn finish(
    writer: staging_writer::StagingAccumulator,
    mut entries: Entries,
    timings: &mut BTreeMap<String, f64>,
    plan: planned::Planned,
) -> Result<Staged, NativeError> {
    let started = Instant::now();
    let rows = writer.finish()?;
    entries.seconds += elapsed_seconds(started);
    timings.insert("staging_seconds".into(), entries.seconds);
    Ok(Staged {
        rows,
        entries,
        parse_bytes: plan.high_water,
        reused: plan.reused,
        rebuilt: plan.rebuilt,
    })
}
