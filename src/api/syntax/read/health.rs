use super::*;
use crate::scan::confined::Sources;
pub(super) fn health(s: &SyntaxSnapshot, root: &Path) -> Result<Value> {
    let sources = Sources::open(root).map_err(failure)?;
    let mut diagnostics = Vec::new();
    let mut fresh = true;
    for file in s.indexed_files() {
        cancel::check().map_err(invalid)?;
        let tree = s.tree(file.path).map_err(failure)?.tree;
        if tree.nodes[0].has_error || !tree.missing_tokens.is_empty() {
            diagnostics.push(file.path);
        }
        fresh &= matches!(
            sources.verified(file.path, file.source, || cancel::check().is_err()),
            Ok(Some(_))
        );
    }
    Ok(
        json!({"format":"syntax-v6","generation":crate::hash::hex_lower(&s.generation()),"graph_readable":true,"freshness":if fresh {"indexed_sources_match"}else{"stale_or_unavailable"},"diagnostics":diagnostics,"pending_migration":false}),
    )
}
