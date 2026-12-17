use super::*;
impl McpServerDescriptor {
    pub fn as_json(&self) -> serde_json::Value {
        json!({
            "name": &self.name,
            "transport": "stdio",
            "command": &self.command,
            "args": &self.args,
            "env": {},
            "cwd": serde_json::Value::Null,
            "setup_config_path": self.setup_config_path.as_ref().map(|path| path.to_string_lossy().to_string()),
            "repo_root": self.repo_root.to_string_lossy(),
            "timeout": self.timeout,
            "tool_policy": self.tool_policy,
        })
    }
}
