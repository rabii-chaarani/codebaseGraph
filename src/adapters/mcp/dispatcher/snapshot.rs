use super::*;
impl Dispatcher {
    pub(super) fn snapshot(&self, options: &McpHttpOptions) -> DispatcherSnapshot {
        DispatcherSnapshot {
            admitted_connections: self.connections.len(),
            active_operation: if self.active_job.is_some() {
                Some(true)
            } else {
                coordinator_active(options)
            },
            overload_rejections: self.overload_rejections,
            deadline_expirations: self.deadline_expirations,
        }
    }
}
