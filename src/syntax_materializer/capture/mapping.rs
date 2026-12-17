use super::*;

pub(super) fn callable(owner: &Owner) -> &'static str {
    if matches!(owner.table.as_str(), "Class" | "Component") {
        "Method"
    } else {
        "Function"
    }
}
pub(in crate::syntax_materializer) fn table_for_capture(
    capture: &str,
    owner: &Owner,
) -> Option<String> {
    let normalized = capture.trim_start_matches('@');
    Some(
        match normalized {
            "definition.class"
            | "definition.struct"
            | "definition.interface"
            | "definition.enum"
            | "definition.union" => "Class",
            "definition.module" | "definition.namespace" | "definition.package" => "Module",
            "definition.component" | "component" => "Component",
            "definition.method" => "Method",

            "definition.function" => callable(owner),
            _ => symbols::lookup(normalized)?,
        }
        .to_string(),
    )
}
