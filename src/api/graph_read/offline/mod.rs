//! Read-only operations over one pinned syntax generation.
mod context;
mod search;
#[cfg(test)]
mod tests;
use crate::{error::NativeError, storage::syntax::SyntaxSnapshot, tree_codec::DecodedTree};
pub use context::{syntax_context, syntax_enclosing, SyntaxRelation};
pub use search::{syntax_search, SyntaxSearch};
use serde::{Deserialize, Serialize};
use std::ops::{Range, RangeInclusive};
type Result<T> = std::result::Result<T, NativeError>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyntaxNodeId {
    pub path: String,
    pub tree_key: String,
    pub ordinal: usize,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SyntaxHit {
    pub id: SyntaxNodeId,
    pub language: String,
    pub kind: &'static str,
    pub field: Option<&'static str>,
    pub preview: Option<String>,
    pub bytes: Range<usize>,
    pub lines: RangeInclusive<usize>,
    pub child_count: usize,
    pub missing: bool,
    pub error: bool,
    pub has_error: bool,
}

#[derive(Debug, Serialize)]
pub struct SyntaxResults {
    pub nodes: Vec<SyntaxHit>,
    pub truncated: bool,
}
fn check_limit(limit: usize) -> Result<()> {
    if !(1..=1000).contains(&limit) {
        return Err(NativeError::InvalidInput(
            "syntax limit must be between 1 and 1000".into(),
        ));
    }
    Ok(())
}

struct Document<'a> {
    path: &'a str,
    key: &'a str,
    language: &'a str,
    tree: DecodedTree,
}
impl<'a> Document<'a> {
    fn open(snapshot: &'a SyntaxSnapshot, path: &'a str) -> Result<Self> {
        let (key, language) = snapshot.identity(path)?;
        Ok(Self {
            path,
            key,
            language,
            tree: snapshot.tree(path)?,
        })
    }
    fn children(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        let nodes = &self.tree.tree.nodes;
        let mut next = i + 1;
        std::iter::from_fn(move || {
            if next >= nodes[i].subtree_end {
                return None;
            }
            let index = next;
            next = nodes[index].subtree_end;
            Some(index)
        })
    }
    fn hit(&self, ordinal: usize) -> SyntaxHit {
        let node = &self.tree.tree.nodes[ordinal];
        SyntaxHit {
            id: SyntaxNodeId {
                path: self.path.into(),
                tree_key: self.key.into(),
                ordinal,
            },
            language: self.language.into(),
            kind: node.kind,
            field: node.field,
            preview: node.preview.clone(),
            bytes: node.bytes.clone(),
            lines: node.lines.clone(),
            child_count: self.children(ordinal).count(),
            missing: node.missing,
            error: node.error,
            has_error: node.has_error,
        }
    }
}
