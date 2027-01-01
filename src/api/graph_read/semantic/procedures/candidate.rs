use super::*;
use reverse::Reverse;
impl Reverse<'_> {
    pub(in super::super) fn read_name<'n>(
        &mut self,
        file: &'n File<'_>,
        i: usize,
    ) -> Option<&'n str> {
        let node = &file.nodes[i];
        if file.uncertain_site(i) {
            self.walk.issue(file.site(i), "unproven_call");
            return None;
        }
        if !binding::identifier(node) {
            return None;
        }
        let Some(name) = binding::name(node) else {
            self.walk.issue(file.site(i), "incomplete_name");
            return None;
        };
        Some(name)
    }
}

impl File<'_> {
    pub(super) fn header(&self, p: usize) -> Option<(&str, &str)> {
        let node = &self.nodes[self.procedure_name(p)?];
        let name = node.preview.as_deref()?;
        (name.len() == node.bytes.len() && name.is_ascii()).then_some((name, self.nodes[p].kind))
    }
}

impl File<'_> {
    // Comments are named siblings in both folded and flat WAT.
    pub(super) fn operands(&self, p: usize) -> impl Iterator<Item = usize> + '_ {
        self.children(p).filter(|&i| {
            !matches!(
                self.nodes[i].kind,
                "line_comment" | "block_comment" | "comment"
            )
        })
    }
}
