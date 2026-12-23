use super::*;
pub(super) fn write_database_isolated_with(
    request: &LadybugWriteRequest,
    mut execute: impl FnMut(&LadybugWriteRequest, LadybugWritePhase) -> Result<u64, NativeError>,
) -> Result<LadybugWriteMetrics, NativeError> {
    prepare_candidate(request)?;
    let phases = statement_phases(request.include_fts, &request.schema_statements);

    let (pre_copy, runtime_loads) = schema::setup(phases.pre_copy);
    let mut high_water_bytes =
        crate::db_writer::phase::with_reserved_schema(Path::new(&request.db_path), || {
            schema::initialize(request, pre_copy, &mut execute)
        })?;
    schedule::visit(request, |step| {
        let phase = phase(request, step, &runtime_loads);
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

fn phase(
    request: &LadybugWriteRequest,
    step: Step<'_>,
    runtime_loads: &[String],
) -> LadybugWritePhase {
    match step {
        Step::Node(i, s) => copy_phase(request, i, s, runtime_loads),
        Step::Connector(i, s) => copy_phase(request, i, s, &[]),
        Step::Index(table) => LadybugWritePhase::Index {
            table: table.into(),
        },
    }
}
