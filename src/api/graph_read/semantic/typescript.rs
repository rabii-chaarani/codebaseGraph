use super::*;
use imports::Import;

impl File<'_> {
    // The named projection omits anonymous type modifiers. Only accept
    // gaps too short to hide "type" before the clause or specifier.
    pub(super) fn ts_import(&self, i: usize) -> Option<Import<'_>> {
        let stmt = &self.nodes[i];
        let [clause, list, spec, rest @ ..] = &self.nodes[i + 1..stmt.subtree_end] else {
            return None;
        };
        if (list.kind, spec.kind) != ("named_imports", "import_specifier")
            || clause.bytes.start > stmt.bytes.start + 9
        {
            return None;
        }
        let (original, local, source, fragment) = match rest {
            [n, s, f] => (n, n, s, f),
            [n, a, s, f] if a.field == Some("alias") => (n, a, s, f),
            _ => return None,
        };
        if original.bytes.start != spec.bytes.start
            || (source.field, fragment.kind) != (Some("source"), "string_fragment")
        {
            return None;
        }
        let module = ts_path::module(fragment)?;
        Some(Import {
            module,
            original: binding::name(original)?,
            local: binding::name(local)?,
        })
    }
}
