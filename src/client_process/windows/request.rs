use super::root::{has_windows_path_prefix, validate_root};
use std::path::Path;

pub(super) fn is_explicit(program: &str) -> Result<bool, String> {
    if program.trim() != program || program.chars().any(char::is_control) {
        return Err(
            "client executable name contains whitespace padding or control characters".to_string(),
        );
    }
    if program.contains('"') {
        return Err("client executable paths must not include command-line quotes".to_string());
    }

    let requested = Path::new(program);
    let explicit_path = program.contains(['/', '\\']) || has_windows_path_prefix(requested);

    if !explicit_path
        && program
            .chars()
            .any(super::root::is_ambiguous_bare_program_char)
    {
        return Err(format!(
            "ambiguous client executable command `{program}`; pass a program name or an explicit path"
        ));
    }

    if explicit_path {
        validate_root(program, requested)?;
    }
    Ok(explicit_path)
}
