use super::available::available;
use crate::storage::locks::path_identity;
use std::path::Path;

pub(super) fn volume(path: &Path) -> Option<(u64, Option<u64>)> {
    for parent in path.ancestors() {
        let dir = if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        };
        match std::fs::symlink_metadata(dir) {
            Ok(m) if m.is_dir() => {
                let device = path_identity(dir).ok()?.fixed_words().0;
                return Some((device, available(dir)));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            _ => return None,
        }
    }
    None
}
