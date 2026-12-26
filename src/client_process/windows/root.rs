use std::path::{Component, Path};

pub(super) fn validate_root(program: &str, requested: &Path) -> Result<(), String> {
    if has_windows_path_prefix(requested) && !requested.is_absolute() {
        return Err(format!(
            "drive-relative client executable path `{program}` is ambiguous"
        ));
    }
    if !requested.is_absolute()
        && requested
            .components()
            .any(|component| matches!(component, Component::RootDir))
    {
        return Err(format!(
            "root-relative client executable path `{program}` is ambiguous"
        ));
    }

    Ok(())
}

pub(super) fn has_windows_path_prefix(path: &Path) -> bool {
    matches!(path.components().next(), Some(Component::Prefix(_)))
}

pub(super) fn is_ambiguous_bare_program_char(character: char) -> bool {
    character.is_whitespace()
        || matches!(
            character,
            '"' | '\'' | '&' | '|' | '<' | '>' | '^' | '%' | '!' | ';' | '(' | ')'
        )
}
