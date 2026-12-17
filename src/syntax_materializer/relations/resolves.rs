use super::*;
pub(super) fn allows(source: &str, target: &str) -> bool {
    matches!(
        source,
        "Reference" | "ImportDeclaration" | "CallExpression" | "TypeAnnotation" | "Decorator"
    ) && (is_symbol_target(target) || matches!(target, "Module" | "Dependency"))
}
