use super::*;
impl PlatformServiceStatus {
    pub(in crate::adapters::mcp::daemon) fn new(
        manager: &'static str,
        manifest_present: bool,
        manifest_current: bool,
    ) -> Self {
        Self {
            manager,
            manifest_present,
            manifest_current,
            loaded: None,
            state: "unknown".to_string(),
            manager_state: None,
            pid: None,
            last_exit_code: None,
            result: None,
            query_error: None,
        }
    }
}
