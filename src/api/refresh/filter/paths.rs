use super::model::WatchPaths;
use std::path::Path;
use std::path::PathBuf;

#[cfg(windows)]
pub(super) fn normalize_windows_verbatim_path(path: &Path) -> PathBuf {
    let normalized = path.to_string_lossy().replace('\\', "/");
    if let Some(stripped) = normalized.strip_prefix("//?/UNC/") {
        PathBuf::from(format!("//{stripped}"))
    } else if let Some(stripped) = normalized.strip_prefix("//?/") {
        PathBuf::from(stripped)
    } else {
        PathBuf::from(normalized)
    }
}

pub(in crate::api::refresh) fn normalize_watch_path(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        normalize_windows_verbatim_path(path)
    }
    #[cfg(not(windows))]
    {
        path.to_path_buf()
    }
}

impl WatchPaths {
    pub(in crate::api::refresh) fn is_protected_path(&self, path: &Path) -> bool {
        let absolute = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.current_dir.join(path)
        };
        let absolute = normalize_watch_path(&absolute);
        self.protected_roots
            .iter()
            .any(|root| absolute.starts_with(normalize_watch_path(root)))
    }

    pub(crate) fn relative_event_path(&self, path: &Path) -> Option<PathBuf> {
        let path = normalize_watch_path(path);
        let source_root = normalize_watch_path(&self.source_root);
        if let Ok(relative) = path.strip_prefix(&source_root) {
            return Some(relative.to_path_buf());
        }
        if path.is_relative() {
            let absolute = normalize_watch_path(&self.current_dir.join(&path));
            if let Ok(relative) = absolute.strip_prefix(&source_root) {
                return Some(relative.to_path_buf());
            }
            return Some(path);
        }
        None
    }
}
