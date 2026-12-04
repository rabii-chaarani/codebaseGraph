use super::{model::ConfigurationWatch, paths::normalize_watch_path};
use std::path::Path;
use std::path::PathBuf;

pub(super) fn file_signature(path: &Path) -> Option<String> {
    crate::hash::sha256_file(path).ok()
}

pub(super) fn capture_config_paths(source_root: &Path, config_path: PathBuf) -> ConfigurationWatch {
    let files = [
        config_path,
        source_root.join(".codebaseGraph").join("config.json"),
    ];
    let signatures = [file_signature(&files[0]), file_signature(&files[1])];
    ConfigurationWatch {
        files,
        signatures,
        ignore_path: source_root.join(".codebaseGraphignore"),
        ignore_signature: None,
    }
}

impl ConfigurationWatch {
    pub(in crate::api::refresh) fn is_configuration_path(
        &self,
        path: &Path,
        current_dir: &Path,
    ) -> bool {
        let absolute = if path.is_absolute() {
            path.to_path_buf()
        } else {
            current_dir.join(path)
        };
        let absolute = normalize_watch_path(&absolute);
        absolute == normalize_watch_path(&self.files[0])
            || absolute == normalize_watch_path(&self.ignore_path)
    }

    pub(in crate::api::refresh) fn configuration_paths(&self) -> [PathBuf; 2] {
        self.files.clone()
    }

    pub(in crate::api::refresh) fn configuration_changed(&self) -> bool {
        self.files
            .iter()
            .zip(self.signatures.iter())
            .any(|(path, signature)| file_signature(path) != *signature)
            || file_signature(&self.ignore_path) != self.ignore_signature
    }

    pub(in crate::api::refresh) fn configuration_key(
        &self,
        path: &Path,
        source_root: &Path,
    ) -> Option<String> {
        let normalized = normalize_watch_path(path);
        self.files
            .iter()
            .map(|candidate| normalize_watch_path(candidate))
            .find(|candidate| *candidate == normalized)
            .map(|candidate| {
                if let Ok(relative) = candidate.strip_prefix(normalize_watch_path(source_root)) {
                    relative.to_string_lossy().replace('\\', "/")
                } else {
                    format!("@config:{}", candidate.to_string_lossy())
                }
            })
    }
}
