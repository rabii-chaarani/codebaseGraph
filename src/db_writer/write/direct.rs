use super::*;
pub(super) fn write_database_once(
    request: &LadybugWriteRequest,
    pending: Vec<String>,
) -> Result<(), NativeError> {
    prepare_candidate(request)?;
    let database = open_ladybug_database_with_threads(
        Path::new(&request.db_path),
        false,
        request.max_num_threads,
    )?;
    let connection = connect_ladybug_database(&database)?;
    load::execute(&connection, request, pending)
}
