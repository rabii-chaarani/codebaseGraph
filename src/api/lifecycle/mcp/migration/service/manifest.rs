use super::*;
use sha2::{Digest, Sha256};
mod v4;
pub(super) use v4::render_systemd;
// Only match v4-generated definitions. Never run an executable named by a manifest.
pub(super) struct Spec {
    executable: PathBuf,
    config_path: PathBuf,
    service_id: String,
    repository_fingerprint: String,
    port: u16,
}
impl Spec {
    pub(super) fn new(root: &Path, legacy: &identity::Legacy) -> Self {
        Self {
            executable: PathBuf::from("__LEGACY_BINARY__"),
            config_path: root.join(".codebaseGraph/config.json"),
            service_id: legacy.id.clone(),
            repository_fingerprint: format!(
                "{:x}",
                Sha256::digest(root.to_string_lossy().as_bytes())
            ),
            port: legacy
                .url
                .split(':')
                .next_back()
                .unwrap()
                .split('/')
                .next()
                .unwrap()
                .parse()
                .unwrap(),
        }
    }
    fn launch_args(&self) -> Vec<String> {
        vec![
            "mcp".into(),
            "daemon".into(),
            "serve".into(),
            "--config".into(),
            self.config_path.to_string_lossy().into_owned(),
            "--port".into(),
            self.port.to_string(),
        ]
    }
    pub(super) fn template(&self) -> String {
        if cfg!(target_os = "macos") {
            v4::render_launchd(self)
        } else if cfg!(windows) {
            v4::render_task_scheduler(self)
        } else {
            render_systemd(self)
        }
    }
    pub(super) fn matches(&self, text: &str) -> bool {
        let template = self.template();
        let (head, tail) = template.split_once("__LEGACY_BINARY__").unwrap();
        let Some(binary) = text.strip_prefix(head).and_then(|s| s.strip_suffix(tail)) else {
            return false;
        };
        !binary.contains(['\n', '\r', '"', '<', '>'])
            && (Path::new(binary)
                .file_stem()
                .is_some_and(|s| s == "codebase-graph"))
    }
}
