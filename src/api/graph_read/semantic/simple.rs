use super::python::Candidate;
use super::*;
impl File<'_> {
    pub(super) fn simple(
        &self,
        i: usize,
        field: &str,
        text: &str,
        kind: &'static str,
    ) -> Candidate {
        let node = self
            .nodes
            .get(i + 1)
            .filter(|n| n.parent == Some(i) && n.field == Some(field))
            .ok_or(Unsupported)?;
        Ok((binding::name(node).ok_or(Unsupported)? == text).then_some((i + 1, kind)))
    }
}
