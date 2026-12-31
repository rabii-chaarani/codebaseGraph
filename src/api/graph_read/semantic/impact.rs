use super::*;
use reverse::Reverse;
use serde_json::{json, Value};
use std::collections::BTreeSet;

impl Reverse<'_> {
    pub(super) fn summary(self, count: usize, operation: &str) -> Value {
        let mut result = self.finish(count);
        if operation == "impact" {
            result["affected"] = Value::Array(affected(&result["edges"]));
        }
        result
    }
}

// The first confirmed edge ends at the selected declaration. Seed it
// before visiting callers so even a direct recursive call cannot add it.
// Breadth-first expansion puts the shortest observed route first.
fn affected(edges: &Value) -> Vec<Value> {
    let mut seen = BTreeSet::new();
    let mut callers = Vec::new();
    for edge in edges.as_array().into_iter().flatten() {
        if seen.is_empty() {
            seen.insert(identity(&edge["callee"]));
        }
        if seen.insert(identity(&edge["caller"])) {
            callers.push(json!({"definition":edge["caller"],"distance":edge["depth"]}));
        }
    }
    callers
}
fn identity(hit: &Value) -> (&str, &str, u64) {
    let id = &hit["id"];
    (
        id["path"].as_str().unwrap(),
        id["tree_key"].as_str().unwrap(),
        id["ordinal"].as_u64().unwrap(),
    )
}
