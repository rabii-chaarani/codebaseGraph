use super::Name;

impl Name {
    pub(super) fn accepts(&self, candidate: &[u8], previous: &[u8]) -> bool {
        !candidate.is_empty()
            && candidate.len() <= self.bytes.len()
            && candidate.is_ascii()
            && candidate != b"."
            && candidate != b".."
            && candidate > previous
            && (self.len == 0 || candidate < &self.bytes[..self.len])
    }
}
