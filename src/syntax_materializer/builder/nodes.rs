mod properties;
mod register;
mod scope;
mod semantic;
mod support;
mod syntax;
use super::NativeBuilder;
use crate::syntax_materializer::*;
use serde_json::{Map, Value};

impl NativeBuilder {
    pub(in crate::syntax_materializer) fn add_node(&mut self, node: GraphNodeRow) -> GraphNodeRow {
        self.nodes
            .entry(node.id.clone())
            .or_insert_with(|| node.clone());
        let added = self.nodes.get(&node.id).cloned().unwrap_or(node);
        self.register_resolvable(&added);
        added
    }

    pub(in crate::syntax_materializer) fn into_rows(self) -> BuiltGraphRows {
        let mut nodes = self.nodes.into_values().collect::<Vec<_>>();
        nodes.sort_by(|left, right| {
            (left.table.as_str(), left.id.as_str()).cmp(&(right.table.as_str(), right.id.as_str()))
        });
        let mut edges = self.edges.into_values().collect::<Vec<_>>();
        edges.sort_by(|left, right| {
            (left.edge_type.as_str(), left.id.as_str())
                .cmp(&(right.edge_type.as_str(), right.id.as_str()))
        });
        BuiltGraphRows { nodes, edges }
    }
}
#[cfg(test)]
#[test]
fn scope_name_uses_label_without_qualification() {
    let row = GraphNodeRow {
        label: "f".into(),
        ..Default::default()
    };
    assert_eq!(scope::name(&row), "f.<scope>");
}

#[cfg(test)]
#[test]
fn syntax_fields_preserve_order() {
    let capture = Capture {
        capture_name: String::new(),
        node_type: "file".into(),
        text: String::new(),
        label: String::new(),
        line_start: None,
        line_end: None,
        byte_start: None,
        byte_end: None,
        fields: vec!["z".into(), "a".into()],
    };
    assert_eq!(
        syntax::fields("id".into(), &capture)["fields"],
        serde_json::json!(["z", "a"])
    );
}
