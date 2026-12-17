use super::*;
pub(super) fn allows(source: &str, target: &str) -> bool {
    matches!(
        source,
        "Reference"
            | "Expression"
            | "CallExpression"
            | "Assignment"
            | "ControlFlowBlock"
            | "TypeAnnotation"
            | "Decorator"
            | "Query"
            | "SecretRef"
    ) && (is_symbol_target(target) || matches!(target, "Module" | "Dependency"))
}
