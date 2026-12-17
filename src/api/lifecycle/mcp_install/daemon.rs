use super::*;
impl InstallPlan {
    pub(super) fn start_daemon(
        &self,
        port: Option<u16>,
        dry_run: bool,
    ) -> Result<Option<Value>, String> {
        if !self.needs_local_daemon {
            return Ok(None);
        }
        let path = self
            .descriptor
            .setup_config_path
            .as_deref()
            .ok_or_else(|| "managed MCP daemon requires a setup config path".to_string())?;
        ensure_managed_daemon(path, port, dry_run).map(Some)
    }
}
