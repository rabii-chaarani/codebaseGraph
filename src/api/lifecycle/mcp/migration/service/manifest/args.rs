use super::*;
impl Spec {
    pub(super) fn launch_args(&self) -> Vec<String> {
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
}
