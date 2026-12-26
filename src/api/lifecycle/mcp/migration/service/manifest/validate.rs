use super::*;
impl Spec {
    pub(in crate::api::lifecycle::mcp::migration::service) fn template(&self) -> String {
        if cfg!(target_os = "macos") {
            v4::render_launchd(self)
        } else if cfg!(windows) {
            v4::render_task_scheduler(self)
        } else {
            render_systemd(self)
        }
    }
    pub(in crate::api::lifecycle::mcp::migration::service) fn matches(&self, text: &str) -> bool {
        let template = self.template();
        let (head, tail) = template.split_once(BINARY).unwrap();
        let Some(binary) = text.strip_prefix(head).and_then(|s| s.strip_suffix(tail)) else {
            return false;
        };
        !binary.contains(['\n', '\r', '"', '<', '>'])
            && (Path::new(binary)
                .file_stem()
                .is_some_and(|s| s == "codebase-graph"))
    }
}
