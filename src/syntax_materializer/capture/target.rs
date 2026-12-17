use super::*;
pub(in crate::syntax_materializer) fn assignment_target_table(
    label: &str,
    owner: &Owner,
    node_type: &str,
) -> &'static str {
    if label.chars().any(|character| character.is_alphabetic())
        && label
            .chars()
            .filter(|character| character.is_alphabetic())
            .all(|character| character.is_uppercase())
    {
        return "Constant";
    }
    if owner.table == "Class" {
        return "ClassAttribute";
    }
    if label.contains('.') {
        return "InstanceAttribute";
    }
    if node_type == "AnnAssign" && owner.table == "Class" {
        return "ClassAttribute";
    }
    "Variable"
}
