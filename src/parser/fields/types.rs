use super::*;
fn node_types(node: Node<'_>) -> BTreeSet<String> {
    let mut types = BTreeSet::new();
    collect_node_types(node, &mut types);
    types
}

fn collect_node_types(node: Node<'_>, types: &mut BTreeSet<String>) {
    let kind = node.kind();
    if !kind.is_empty() {
        types.insert(kind.to_string());
    }
    for child in named_children(node) {
        collect_node_types(child, types);
    }
}
#[derive(Default)]
pub(super) struct FieldTypes {
    direct: Map<String, Value>,
    descendants: Map<String, Value>,
}

/// Both maps are populated together, including synthetic type declarations.
pub(super) fn publish(types: FieldTypes, fields: &mut BTreeMap<String, Value>) {
    if types.direct.is_empty() {
        return;
    }
    fields.insert("_field_types".into(), Value::Object(types.direct));
    fields.insert(
        "_field_descendant_types".into(),
        Value::Object(types.descendants),
    );
}
/// Collect each child kind once in deterministic order for the wire format.

pub(super) fn record(types: &mut FieldTypes, name: &str, child: Node<'_>) {
    types
        .direct
        .insert(name.to_string(), Value::from(child.kind()));
    types
        .descendants
        .insert(name.to_string(), json!(node_types(child)));
}
