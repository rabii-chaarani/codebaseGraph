use super::*;
impl SetupPlan<'_> {
    pub(super) fn message(&self, rollback_message: String) -> String {
        if !self.options.skip_mcp_config
            && self.options.mcp_client != "none"
            && self.options.mcp_config_path.is_none()
        {
            return format!(
                "{rollback_message}; native client registration rollback is best effort; inspect the host config if native installation ran"
            );
        }
        rollback_message
    }
}
