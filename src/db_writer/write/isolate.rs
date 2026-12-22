use super::*;
#[cfg(test)]
pub(super) fn write_database_isolated_with(
    request: &LadybugWriteRequest,
    execute: impl FnMut(&LadybugWriteRequest, LadybugWritePhase) -> Result<u64, NativeError>,
) -> Result<LadybugWriteMetrics, NativeError> {
    run(request, Vec::new(), execute)
}

pub(super) fn run(
    request: &LadybugWriteRequest,
    mut pending: Vec<String>,
    mut execute: impl FnMut(&LadybugWriteRequest, LadybugWritePhase) -> Result<u64, NativeError>,
) -> Result<LadybugWriteMetrics, NativeError> {
    prepare_candidate(request)?;
    let phases = statement_phases(request.include_fts, &request.schema_statements);

    let (pre_copy, runtime_loads) = schema::setup(phases.pre_copy);
    let mut high_water_bytes = schema::initialize(request, pre_copy, &mut execute)?;
    schedule::visit(request, |step| {
        if let Some(statements) = relations::before(&step, &mut pending) {
            high_water_bytes =
                high_water_bytes.max(schema::initialize(request, statements, &mut execute)?);
        }
        let phase = phase::from_step(request, step, &runtime_loads);
        high_water_bytes = high_water_bytes.max(execute(request, phase)?);
        Ok(())
    })?;
    schema::complete(
        request,
        phases.post_copy,
        runtime_loads,
        execute,
        high_water_bytes,
    )
}

mod phase;
