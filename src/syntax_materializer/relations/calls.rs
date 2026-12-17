pub(super) fn allows(source: &str, target: &str) -> bool {
    matches!(
        source,
        "Function"
            | "Method"
            | "CallExpression"
            | "Decorator"
            | "APIEndpoint"
            | "Route"
            | "Component"
    ) && matches!(
        target,
        "CallExpression" | "Function" | "Method" | "Class" | "APIEndpoint"
    )
}
