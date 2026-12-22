use super::*;
#[cfg(test)]
pub(super) fn write_database_isolated_with(
    request: &LadybugWriteRequest,
    execute: impl FnMut(&LadybugWriteRequest, LadybugWritePhase) -> Result<u64, NativeError>,
) -> Result<LadybugWriteMetrics, NativeError> {
    write_database_isolated(request, IndexKind::Hash, execute)
}

pub(super) fn write_database_isolated(
    request: &LadybugWriteRequest,
    single: IndexKind,
    mut execute: impl FnMut(&LadybugWriteRequest, LadybugWritePhase) -> Result<u64, NativeError>,
) -> Result<LadybugWriteMetrics, NativeError> {
    prepare_candidate(request)?;
    let phases = statement_phases(request.include_fts, &request.schema_statements);

    let (pre_copy, runtime_loads) = schema::setup(phases.pre_copy);
    let mut high_water_bytes =
        crate::db_writer::phase::with_reserved_schema(Path::new(&request.db_path), || {
            schema::initialize(request, pre_copy, &mut execute)
        })?;
    schedule::visit_with(request, single, |step, kind| {
        let phase = phase(request, step, kind, &runtime_loads);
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
