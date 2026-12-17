use super::*;
/// Bounded, noncreating presence diagnostic. Collection and complete accounting
/// belong to the maintenance worker; runtime resolution never sweeps runs.
pub(in crate::api::context) fn direct_run_presence(state_dir: &Path) -> (bool, usize) {
    use crate::storage::locks::{path_identity, RootedDirectory};
    let path = state_dir.join("direct-runs");
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return (false, 0),
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
        _ => return (true, 0),
    }
    let root = match path_identity(&path)
        .ok()
        .and_then(|identity| RootedDirectory::open_readonly_root(&path, identity).ok())
    {
        Some(root) => root,
        None => return (true, 0),
    };
    let mut first = false;
    let mut known_run = 0;
    let result = root.visit_entries(&mut [0; 4096], &mut |name| {
        first = true;
        known_run = usize::from(root.open_directory_readonly(name).is_ok());
        Err(std::io::ErrorKind::Interrupted.into())
    });
    (first || result.is_err(), known_run)
}
