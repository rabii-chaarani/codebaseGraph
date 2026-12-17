use super::{ExecutableKind, Path, PathBuf};

pub(super) fn candidates(
    program: &str,
    explicit_path: bool,
) -> Result<Vec<(PathBuf, ExecutableKind)>, String> {
    let requested = Path::new(program);
    match windows_kind(requested) {
        Some(kind) => Ok(vec![(requested.to_path_buf(), kind)]),
        None if requested.extension().is_none() && !explicit_path => Ok([
            ("exe", ExecutableKind::Direct),
            ("cmd", ExecutableKind::Batch),
            ("bat", ExecutableKind::Batch),
        ]
            .into_iter()
            .map(|(extension, kind)| (PathBuf::from(format!("{program}.{extension}")), kind))
            .collect()),
        None if explicit_path => {
            Err(format!(
                "explicit Windows client executable path `{program}` must end in .exe, .cmd, or .bat"
            ))
        }
        None => {
            Err(format!(
                "unsupported Windows client executable suffix in `{program}`; supported suffixes are .exe, .cmd, and .bat"
            ))
        }
    }
}

fn windows_kind(path: &Path) -> Option<ExecutableKind> {
    let extension = path.extension().and_then(|ext| ext.to_str())?;
    match extension.to_ascii_lowercase().as_str() {
        "exe" => Some(ExecutableKind::Direct),
        "cmd" | "bat" => Some(ExecutableKind::Batch),
        _ => None,
    }
}
