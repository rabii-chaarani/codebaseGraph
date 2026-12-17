pub(super) fn allows(source: &str, target: &str) -> bool {
    matches!(source, "File" | "Module" | "Scope")
        && matches!(
            target,
            "ImportDeclaration" | "Dependency" | "Module" | "Symbol"
        )
}
