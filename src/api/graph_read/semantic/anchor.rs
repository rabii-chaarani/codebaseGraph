//! Select a node within one immutable file. Tree keys alone are insufficient
//! because identical content can be indexed under multiple paths.
//! Byte selectors use the innermost half-open named span.
use super::*;

pub(super) struct File<'a> {
    pub(super) path: &'a str,
    pub(super) key: &'a str,
    pub(super) language: &'a str,
    pub(super) nodes: Vec<NamedNode>,
}

impl<'a> SemanticTarget<'a> {
    pub(super) fn path(self) -> &'a str {
        match self {
            Self::Byte { path, .. } => path,
            Self::Node(id) => &id.path,
        }
    }
}

impl<'a> File<'a> {
    pub(super) fn open(snapshot: &'a SyntaxSnapshot, path: &'a str) -> Result<Self> {
        // Use inventory identity and payload from the same lease.
        let (key, language) = snapshot.identity(path)?;
        let nodes = snapshot.tree(path)?.tree.nodes;
        Ok(Self {
            path,
            key,
            language,
            nodes,
        })
    }

    pub(super) fn select(&self, target: SemanticTarget<'_>) -> Result<usize> {
        // A prior generation may still refer to this path with a different tree.
        // Never reinterpret its ordinal inside the new document.
        let i = match target {
            SemanticTarget::Byte { byte, .. } => {
                self.nodes.iter().rposition(|n| n.bytes.contains(&byte))
            }
            SemanticTarget::Node(id) if id.tree_key == self.key => Some(id.ordinal),
            _ => None,
        };
        i.filter(|&i| i < self.nodes.len())
            .ok_or_else(|| NativeError::InvalidInput("invalid or stale semantic target".into()))
    }
}
