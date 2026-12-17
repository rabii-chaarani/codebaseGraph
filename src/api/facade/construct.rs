use super::*;
impl CodebaseGraphApi<ApiCore> {
    pub fn new() -> Self {
        Self::from_core(ApiCore::new())
    }
}
impl Default for CodebaseGraphApi<ApiCore> {
    fn default() -> Self {
        Self::new()
    }
}
