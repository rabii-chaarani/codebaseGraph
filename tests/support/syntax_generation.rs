use codebase_graph::api::SyntaxSnapshot;
use std::path::Path;

/// Validate the durable active reference and its inventory before comparing IDs.
pub fn generation(repo: &Path) -> String {
    let snapshot = SyntaxSnapshot::open(&repo.join(".codebaseGraph/syntax-v6")).unwrap();
    snapshot
        .generation()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
