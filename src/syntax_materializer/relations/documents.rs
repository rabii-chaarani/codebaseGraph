use super::*;
pub(super) fn allows(source: &str, target: &str) -> bool {
    matches!(
        source,
        "DocumentationSource" | "DocumentationChunk" | "Literal"
    ) && (matches!(target, "Repository" | "File" | "Module") || is_declaration(target))
}
