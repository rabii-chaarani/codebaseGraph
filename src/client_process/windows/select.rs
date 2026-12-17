use super::super::{
    absolute_path, validate_batch_script_path, ClientExecutable, ExecutableKind, Path,
};

pub(super) fn select(
    candidate: &Path,
    kind: ExecutableKind,
    current_dir: &Path,
) -> Result<Option<ClientExecutable>, String> {
    let path = absolute_path(candidate, current_dir)?;
    if !path.is_file() {
        return Ok(None);
    }
    if kind == ExecutableKind::Batch {
        validate_batch_script_path(&path)?;
    }
    Ok(Some(ClientExecutable { path, kind }))
}
