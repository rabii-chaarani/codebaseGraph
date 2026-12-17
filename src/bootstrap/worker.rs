use std::path::Path;
pub(super) fn write_phase(paths: &[String]) -> Result<(), String> {
    crate::process_lifecycle::validate_inherited_containment()?;
    match paths {
        [] => Err("Ladybug write phase requires a request path".into()),
        [request] => crate::db_writer::execute_phase_file(Path::new(request)),
        _ => Err("Ladybug write phase accepts exactly one request path".into()),
    }
}

pub(super) fn materialize(paths: &[String]) -> Result<(), String> {
    crate::process_lifecycle::validate_inherited_containment()?;
    match paths {
        [] | [_] => Err("materialization worker requires request and result paths".into()),
        [request, result] => crate::materialization_worker::execute_worker_file(
            Path::new(request),
            Path::new(result),
        ),
        _ => Err("materialization worker accepts exactly request and result paths".into()),
    }
}
