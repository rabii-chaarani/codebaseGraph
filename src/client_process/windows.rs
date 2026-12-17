mod root;
mod select;
use super::{ClientExecutable, ExecutableKind, Path, PathBuf};
use select::select;
mod names;
mod request;

pub(super) fn discover_windows(
    program: &str,
    path_entries: &[PathBuf],
    current_dir: &Path,
) -> Result<Option<ClientExecutable>, String> {
    let explicit = request::is_explicit(program)?;
    let candidates = names::candidates(program, explicit)?;
    if explicit {
        return select(Path::new(program), candidates[0].1, current_dir);
    }
    // PATH order takes precedence over suffix preference.
    for directory in path_entries {
        for (name, kind) in &candidates {
            if let Some(found) = select(&directory.join(name), *kind, current_dir)? {
                return Ok(Some(found));
            }
        }
    }
    Ok(None)
}
