use super::*;
impl SetupPlan<'_> {
    pub(super) fn payload(&self, changes: SetupChanges) -> Value {
        let paths = &self.paths;
        let runtime = resolved_install_runtime(self.source_root);
        let materialization = changes.materialization;
        let mut payload = json!({
                    "ok": true,
                    "repo_root": self.source_root,
                    "repo_name": paths.repo_name,
                    "state_dir": paths.state_dir,
        });
        paths::attach(&mut payload, paths, runtime.as_ref().ok());
        storage::attach(&mut payload, paths, runtime.as_ref().ok());
        payload["config_action"] = json!(changes.config_action);
        payload["mcp_config"] = changes.mcp_config;
        payload["agent_hooks"] = changes.agent_hooks;
        payload["instructions"] = changes.instructions;
        if materialization["storage_format"] == "syntax-v6" {
            attach_syntax(&mut payload, &materialization, &paths.state_dir);
        }
        summary::attach(&mut payload, materialization);
        payload
    }
}

fn attach_syntax(payload: &mut Value, materialization: &Value, dir: &Path) {
    for field in ["storage_format", "active_generation", "cleanup_pending"] {
        payload[field] = materialization[field].clone();
    }
    payload["storage_root"] = json!(dir.join("syntax-v6"));
    for field in ["db_path", "database_path", "manifest_path"] {
        payload.as_object_mut().unwrap().remove(field);
    }
}
