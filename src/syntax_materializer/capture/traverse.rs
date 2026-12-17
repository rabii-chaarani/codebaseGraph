use super::*;
pub(super) fn should_traverse_child(
    parent: TreeNodeRef<'_>,
    child: TreeNodeRef<'_>,
    language: &str,
) -> bool {
    if language == "python" {
        if parent.node_type() == "attribute" {
            return json_field_label(parent, "value")
                .is_some_and(|label| label == tree_label(child));
        }

        if python::skip(parent.node_type(), child.node_type()) {
            return false;
        }
    }
    if child.node_type() == "block" {
        return true;
    }
    !is_import(parent.node_type(), child.node_type())
        || (language == "python" && child.node_type() == "dotted_name")
}
fn is_import(parent: &str, child: &str) -> bool {
    matches!(
        parent,
        "import_statement" | "import_from_statement" | "import_declaration" | "use_declaration"
    ) && matches!(
        child,
        "identifier"
            | "dotted_name"
            | "aliased_import"
            | "import_list"
            | "string"
            | "interpreted_string_literal"
            | "raw_string_literal"
            | "string_literal"
    )
}
