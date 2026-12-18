use super::*;
mod v4;
const BINARY: &str = "__LEGACY_BINARY__";
pub(super) use v4::render_systemd;
// Only match v4-generated definitions. Never run an executable named by a manifest.
pub(super) struct Spec {
    config_path: PathBuf,
    service_id: String,
    repository_fingerprint: String,
    port: u16,
}
impl Spec {
    pub(super) fn new(root: &Path, legacy: &identity::Legacy) -> Self {
        Self {
            config_path: root.join(".codebaseGraph/config.json"),
            service_id: legacy.id.clone(),
            repository_fingerprint: legacy.fingerprint.clone(),
            port: legacy.port,
        }
    }
}
mod args;
mod validate;
