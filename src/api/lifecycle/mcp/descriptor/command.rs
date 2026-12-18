use super::*;
pub(super) fn resolve(config_path: &Path) -> (String, Vec<String>) {
    (
        server_command(),
        vec![
            "mcp".into(),
            "start".into(),
            "--config".into(),
            config_path.to_string_lossy().into_owned(),
        ],
    )
}
