use std::path::Path;

pub(super) fn validate_batch_script_path(path: &Path) -> Result<(), String> {
    let path_text = path.as_os_str().to_string_lossy();
    if path_text.chars().any(char::is_control) {
        return Err(
            "Windows batch client script paths cannot contain control characters".to_string(),
        );
    }
    if path_text.contains('%') {
        return Err(
            "Windows batch client script paths cannot contain `%` expansion markers".to_string(),
        );
    }
    if path_text.contains('"') {
        return Err("Windows batch client script paths cannot contain quotes".to_string());
    }
    let normalized = path_text.replace('/', "\\");
    if normalized.starts_with("\\\\?\\") || normalized.starts_with("\\\\.\\") {
        return Err(
            "Windows batch client script paths cannot use verbatim or device prefixes".to_string(),
        );
    }
    Ok(())
}

pub(super) fn validate_arguments(args: &[String]) -> Result<(), String> {
    if args
        .iter()
        .any(|arg| arg.contains('\r') || arg.contains('\n'))
    {
        return Err(
            "Windows batch client arguments cannot contain carriage returns or line feeds"
                .to_string(),
        );
    }
    Ok(())
}
