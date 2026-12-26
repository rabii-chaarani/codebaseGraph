use super::*;
pub(super) fn normalize_markdown_file_name(file_name: &str) -> Result<String, AuthoringError> {
    if file_name.is_empty() {
        return Err(AuthoringError::invalid_request(
            "page path must not be blank",
        ));
    }

    let path = Path::new(file_name);
    match path.extension().and_then(|value| value.to_str()) {
        None => Ok(format!("{file_name}.md")),
        Some(ext) if ext.eq_ignore_ascii_case("md") => Ok(file_name.to_string()),
        Some(_) => Err(AuthoringError::invalid_request(
            "page paths must end with `.md` or omit the extension",
        )),
    }
}

pub(super) fn reject_reserved_target(path: &str) -> Result<(), AuthoringError> {
    let file_name = Path::new(path)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if matches!(file_name.as_str(), "index.md" | "log.md") {
        return Err(AuthoringError::invalid_request(format!(
            "`{path}` is a reserved OKF source path"
        )));
    }
    Ok(())
}
