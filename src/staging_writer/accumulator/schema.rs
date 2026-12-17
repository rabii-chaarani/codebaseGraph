use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default)]
pub(super) struct RelationConstraints {
    pairs_by_relation: BTreeMap<String, (BTreeSet<String>, BTreeSet<String>)>,
}

mod constraints;
#[cfg(test)]
#[test]
fn declared_constraints_filter_pairs_but_ignore_incomplete_relations() {
    let rules = RelationConstraints::from_schema(
        &serde_json::json!({"relation_types":[{"name":"link","source_types":["A"],"target_types":["B"]},{"name":"empty","source_types":["A"]}]}),
    );
    assert!(rules.allows("link", "A", "B"));
    assert!(!rules.allows("link", "B", "A"));
    assert!(rules.allows("empty", "B", "A"));
}
