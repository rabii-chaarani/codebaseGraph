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

impl File<'_> {
    // The intervening formal_parameters node must be the actual function
    // parameter list, never a descendant type signature or callback.
    pub(super) fn owns_parameter(&self, i: usize, scope: usize) -> bool {
        let Some(list) = self.nodes[i].parent else {
            return false;
        };
        self.nodes[list].parent == Some(scope)
            && self.nodes[list].field == Some("parameters")
            && self.function(scope) == Some(scope)
    }
}
