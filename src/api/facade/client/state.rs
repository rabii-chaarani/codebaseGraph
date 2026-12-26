use super::*;
impl CoordinatorCodebaseGraphApi {
    pub(crate) fn drain_owned_operation(&self) {
        self.client.drain_owned_operation();
    }
}
