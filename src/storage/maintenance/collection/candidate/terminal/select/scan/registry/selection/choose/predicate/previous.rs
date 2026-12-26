use super::Applies;

impl Applies<'_> {
    pub(super) fn after_name(&self, name: &[u8]) -> bool {
        match self.previous {
            [] => !matches!(name, b"." | b".."),
            previous => name > previous,
        }
    }
}
