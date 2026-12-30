use std::path::Path;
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
