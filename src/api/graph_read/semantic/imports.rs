use super::*;
use binding::name;
use python::Candidate;

pub(super) struct Import<'a> {
    pub(super) module: &'a str,
    pub(super) original: &'a str,
    pub(super) local: &'a str,
}

impl File<'_> {
    // Match the complete preorder slice. Extra names, relative prefixes,
    // wildcard imports and dotted module paths must not be silently dropped.
    pub(super) fn import(&self, i: usize) -> Option<Import<'_>> {
        let nodes = &self.nodes[i + 1..self.nodes[i].subtree_end];
        let (module, original, local) = match nodes {
            [m, a, n, b] if (m.kind, n.kind) == ("dotted_name", "dotted_name") => (a, b, b),
            [m, a, alias, n, b, c]
                if (m.kind, alias.kind, n.kind, c.field)
                    == (
                        "dotted_name",
                        "aliased_import",
                        "dotted_name",
                        Some("alias"),
                    ) =>
            {
                (a, b, c)
            }
            _ => return None,
        };
        Some(Import {
            module: name(module)?,
            original: name(original)?,
            local: name(local)?,
        })
    }

    pub(super) fn import_binding(&self, i: usize, wanted: &str) -> Candidate {
        // The initial model admits unconditional module-level imports only.
        if self.parent_kind(i) != "module" {
            return Err(Unsupported);
        }
        let entry = self.import(i).ok_or(Unsupported)?;
        Ok((entry.local == wanted).then_some((i, "import")))
    }
}
