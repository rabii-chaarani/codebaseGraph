use super::*;
pub(super) fn allows(source: &str, target: &str) -> bool {
    (matches!(source, "Repository" | "File" | "Module" | "Dependency")
        || is_declaration(source)
        || is_expression(source)
        || is_documentation(source))
        && matches!(target, "SyntaxCapture" | "File" | "DocumentationChunk")
}
