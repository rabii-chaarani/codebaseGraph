use super::*;
impl TreeNodeRef<'_> {
    pub(in crate::syntax_materializer) fn capture_name(&self) -> &str {
        &self.node.capture_name
    }

    pub(in crate::syntax_materializer) fn field_name(&self) -> Option<&str> {
        self.node.field_name.as_deref()
    }

    pub(in crate::syntax_materializer) fn field_keys(&self) -> Vec<String> {
        self.node.fields.keys().cloned().collect()
    }

    pub(in crate::syntax_materializer) fn field_value(&self, field: &str) -> Option<Value> {
        self.node.fields.get(field).cloned()
    }

    pub(in crate::syntax_materializer) fn field_label(&self, field: &str) -> Option<String> {
        self.field_value(field).as_ref().and_then(json_value_label)
    }
}
