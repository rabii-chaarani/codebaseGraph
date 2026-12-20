use super::*;
#[derive(Default)]
pub(super) struct FieldTypes {
    pub(super) field_types: Map<String, Value>,
    pub(super) field_descendant_types: Map<String, Value>,
}
impl FieldTypes {
    pub(super) fn record(&mut self, name: &str, child: Node<'_>) {
        self.field_types
            .insert(name.to_string(), json!(child.kind()));
        self.field_descendant_types.insert(
            name.to_string(),
            json!(node_types(child).into_iter().collect::<Vec<_>>()),
        );
    }
}
