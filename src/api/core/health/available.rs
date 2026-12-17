use super::*;
impl RefreshHealthFacts<'_> {
    pub(super) fn available(&self) -> bool {
        self.graph_readable
            && self.enabled != Some(false)
            && self.state == "running"
            && self.task_alive == Some(true)
            && !self.has_error
    }
}
