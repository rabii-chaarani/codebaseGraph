use super::*;
impl MaintenanceCompletion<'_> {
    pub(in crate::api::core) fn request(&mut self) {
        if let Some(client) = self.client.take() {
            client.request(
                crate::storage::maintenance::collection::scheduler::Trigger::Completion,
                false,
            );
        }
    }
}
impl Drop for MaintenanceCompletion<'_> {
    fn drop(&mut self) {
        self.request();
    }
}
