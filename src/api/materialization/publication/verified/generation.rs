use super::*;
impl NativeVerifiedGeneration<'_> {
    pub(crate) fn generation_id(&self) -> &str {
        debug_assert_eq!(self.read.generation_id, self.published);
        self.published
    }
    pub(crate) fn previous_generation_id(&self) -> Option<&str> {
        self.session
            .base_generation
            .as_ref()
            .map(|generation| generation.generation_id.as_str())
    }
}
