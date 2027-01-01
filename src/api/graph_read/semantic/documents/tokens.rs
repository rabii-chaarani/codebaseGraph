use super::*;
impl File<'_> {
    pub(super) fn literal(&self, i: usize) -> Option<&str> {
        let n = &self.nodes[i];
        let text = n.preview.as_deref()?;
        (text.len() == n.bytes.len() && text.is_ascii()).then_some(text)
    }
}
pub(super) fn simple(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}
pub(super) fn valid(value: &str) -> Option<&str> {
    (!value.is_empty()
        && !value.contains(['&', '%', '#'])
        && !value.bytes().any(|b| b.is_ascii_whitespace()))
    .then_some(value)
}
