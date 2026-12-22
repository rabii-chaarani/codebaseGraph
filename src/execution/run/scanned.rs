use super::*;
pub(super) fn execute_scanned_materialization(
    mut scan: scan::SourceScan,
    mut phase_timings: BTreeMap<String, f64>,
) -> Result<NativeSyntaxMaterializationResponse, Failure> {
    let request = &scan.input;
    // A write invocation always assembles a complete candidate generation. Even a
    // source no-op must validate/reuse every artifact,
    // and produce a self-contained database that can be published atomically.
    fs::create_dir_all(&request.staging_dir).map_err(|error| failure::staging(error.into()))?;

    let chunk = limits::spill_bytes(request.spill_chunk_mib)?;
    let staged = stage::run(&mut scan, chunk, &mut phase_timings)?;
    let digest = scan.input.graph_build_compatibility_digest()?;
    // The scan's supported-source index and planner maps are no longer needed.
    // Release them before entering native database loading; only compact result
    // data and the small COPY statement list cross that phase boundary.

    drop(std::mem::take(&mut scan.supported));
    drop(std::mem::take(&mut scan.profiles));
    let metrics = output::write(&scan.input, &staged.rows, chunk, &mut phase_timings)?;
    Ok(response::assemble(
        scan,
        staged,
        phase_timings,
        digest,
        metrics,
    ))
}
