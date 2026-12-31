use super::*;

impl File<'_> {
    pub(super) fn binding(&self, ordinal: usize, kind: &'static str) -> Resolution {
        let node = &self.nodes[ordinal];
        let id = SyntaxNodeId {
            path: self.path.clone(),
            tree_key: self.key.into(),
            ordinal,
        };
        let hit = SyntaxHit {
            id,
            language: self.language.into(),
            kind: node.kind,
            field: node.field,
            preview: node.preview.clone(),
            bytes: node.bytes.clone(),
            lines: node.lines.clone(),
            child_count: 0,
            missing: false,
            error: false,
            has_error: false,
        };
        Resolution {
            status: Resolved,
            definition: Some(hit),
            evidence: Some(kind),
            files_examined: 1,
            complete: true,
        }
    }
}

pub(super) fn name(node: &NamedNode) -> Option<&str> {
    let text = node.preview.as_deref()?;
    (identifier(node) && text.len() == node.bytes.len() && text.is_ascii() && !text.contains('#'))
        .then_some(text)
}

// In a TypeScript object literal, { f } reads f. A property key in
// { f: value } and a destructuring pattern have different node kinds.
pub(super) fn identifier(node: &NamedNode) -> bool {
    matches!(node.kind, "identifier" | "shorthand_property_identifier")
}
