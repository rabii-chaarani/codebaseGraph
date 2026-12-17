use super::*;
pub(crate) fn execute_phase_file(path: &Path) -> Result<(), String> {
    process_lifecycle::validate_inherited_containment()?;
    let file = fs::File::open(path)
        .map_err(|error| format!("failed to open Ladybug phase request: {error}"))?;
    let request: LadybugWritePhaseRequest = serde_json::from_reader(BufReader::new(file))
        .map_err(|error| format!("failed to parse Ladybug phase request: {error}"))?;
    validate_phase_protocol(request.version)?;
    let _database_use =
        crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease::acquire_shared(
            &request.db_path,
        )
        .map_err(|error| error.to_string())?;
    #[cfg(debug_assertions)]
    wait_for_test_phase_barrier(path)?;
    execute_phase(&request).map_err(|error| error.to_string())?;
    #[cfg(debug_assertions)]
    record_test_phase_result(&request)?;
    Ok(())
}
