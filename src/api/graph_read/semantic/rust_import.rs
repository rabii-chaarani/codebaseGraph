use super::*;
use imports::Import;
impl File<'_> {
    // Match exactly crate::module::function with an optional local alias.
    pub(super) fn rust_import(&self, i: usize) -> Option<Import<'_>> {
        if !matches!(self.path.as_str(), "src/main.rs" | "src/lib.rs")
            || self.nodes[i].parent != Some(0)
        {
            return None;
        }
        let (root, m, f, local) = match &self.nodes[i + 1..self.nodes[i].subtree_end] {
            [_, _, r, m, f] => (r, m, f, f),
            [a, _, _, r, m, f, l] if a.kind == "use_as_clause" => (r, m, f, l),
            _ => return None,
        };
        let module = binding::name(m)?;
        if root.kind != "crate" || !self.external_mod(module) {
            return None;
        }
        Some(Import {
            module,
            original: binding::name(f)?,
            local: binding::name(local)?,
        })
    }
}
