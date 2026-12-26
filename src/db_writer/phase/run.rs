use super::*;
pub(in crate::db_writer) fn run_isolated_phase(
    request: &LadybugWritePhaseRequest,
) -> Result<u64, NativeError> {
    let _database_use =
        crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease::acquire_shared(
            &request.db_path,
        )?;
    let executable = PHASE_WORKER_EXECUTABLE.get().ok_or_else(|| {
        NativeError::InvalidInput("Ladybug phase worker executable is not registered".to_string())
    })?;

    let request = binding::absolute(request)?;
    let inherited = process_lifecycle::inherited_containment().map_err(NativeError::Database)?;
    let registry_root = binding::registry(inherited)?;
    launch::run(&request, executable, inherited, registry_root)
}
