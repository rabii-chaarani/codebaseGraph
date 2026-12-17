use super::*;
pub(super) fn normalize_directory_path(input: &str) -> Result<String, AuthoringError> {
    let segments = normalize_relative_path(input, false)?;
    Ok(segments.join("/"))
}

pub(super) fn normalize_relative_path(
    input: &str,
    allow_file_name: bool,
) -> Result<Vec<String>, AuthoringError> {
    if input.trim().is_empty() {
        return Err(AuthoringError::invalid_request("path must not be blank"));
    }

    let path = Path::new(input);
    if path.is_absolute() {
        return Err(AuthoringError::path_outside_repository(input));
    }

    let mut segments = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(value) => segments.push(value.to_string_lossy().to_string()),
            Component::CurDir if allow_file_name => {}
            _ => return Err(AuthoringError::path_outside_repository(input)),
        }
    }

    if segments.is_empty() {
        return Err(AuthoringError::invalid_request("path must not be blank"));
    }
    Ok(segments)
}
