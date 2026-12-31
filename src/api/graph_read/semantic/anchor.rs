//! Select a node within one immutable file. Tree keys alone are insufficient
//! because identical content can be indexed under multiple paths.
//! Byte selectors use the innermost half-open named span.
use super::*;

pub(super) struct File<'a> {
    pub(super) path: String,
    pub(super) key: &'a str,
    pub(super) language: &'a str,
    pub(super) nodes: Vec<NamedNode>,
}

impl<'a> File<'a> {
    pub(super) fn open(snapshot: &'a SyntaxSnapshot, path: &str) -> Result<Self> {
        // Use inventory identity and payload from the same lease.
        let (key, language) = snapshot.identity(path)?;
        let nodes = snapshot.tree(path)?.tree.nodes;
        Ok(Self {
            path: path.to_owned(),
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

use imports::Import;

impl Import<'_> {
    // Both lookup candidates are inventory probes. Only a unique file is
    // decoded, and a corrupt file cannot trigger fallback to its alternative.
    pub(super) fn path(
        &self,
        snapshot: &SyntaxSnapshot,
    ) -> std::result::Result<String, ResolutionStatus> {
        let file = format!("{}.py", self.module);
        let package = format!("{}/__init__.py", self.module);
        match (
            snapshot.identity(&file).is_ok(),
            snapshot.identity(&package).is_ok(),
        ) {
            (true, false) => Ok(file),
            (false, true) => Ok(package),
            (true, true) => Err(Ambiguous),
            _ => Err(Unresolved),
        }
    }
}
