use super::*;
impl SetupPlan<'_> {
    pub(super) fn rollback_daemon(&self) -> Option<String> {
        let options = self.options;
        let http_client = options.mcp_transport.resolved() == McpTransport::HttpDaemon
            && (options.mcp_client == "all" || !manual_metadata_client(&options.mcp_client));
        if !self.before.daemon_existed && (self.hooks_require_daemon || http_client) {
            stop_managed_daemon(&self.paths.config_path, true, false).err()
        } else {
            None
        }
    }
}
