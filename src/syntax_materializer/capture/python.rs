pub(super) fn skip(parent: &str, child: &str) -> bool {
    if matches!(child, "parameters" | "decorator") {
        return true;
    }
    if matches!(parent, "class_definition" | "function_definition")
        && matches!(child, "identifier" | "type" | "type_identifier")
    {
        return true;
    }
    if matches!(child, "identifier" | "type_identifier")
        && !matches!(parent, "assignment" | "call" | "attribute")
    {
        return true;
    }
    false
}
