use super::{is_declaration, is_documentation, is_expression, is_symbol_target};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Deserialize)]
pub(super) struct RelationSpecPayload {
    #[serde(default)]
    pub(super) name: String,
    #[serde(default)]
    pub(super) source_types: Vec<String>,
    #[serde(default)]
    pub(super) target_types: Vec<String>,
}

#[derive(Clone, Default)]
pub(super) struct RelationAllowlist {
    pub(super) enabled: bool,
    pub(super) pairs_by_relation: HashMap<String, HashSet<(String, String)>>,
}

mod calls;
mod defaults;
mod documents;
mod evidence;
mod imports;
mod metadata;
mod policy;
mod references;
mod resolves;
pub(super) use defaults::default_relation_allowed;
#[cfg(test)]
#[test]
fn call_edges_exclude_file_targets() {
    assert!(calls::allows("Function", "Method"));
    assert!(!calls::allows("Function", "File"));
}
