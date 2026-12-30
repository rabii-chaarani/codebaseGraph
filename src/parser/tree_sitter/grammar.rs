use super::LanguageProfile;
use tree_sitter_language::LanguageFn;
pub(in crate::parser) struct Grammar {
    pub name: &'static str,
    pub language: LanguageFn,
    pub nodes: &'static str,
}
// Package and language aliases are checked in the original precedence order.
// TSX must precede TypeScript because they share a grammar package.
type Entry = (Option<&'static str>, &'static str, LanguageFn, &'static str);
const GRAMMARS: [Entry; 12] = [
    (
        Some("tree_sitter_c"),
        "c",
        tree_sitter_c::LANGUAGE,
        tree_sitter_c::NODE_TYPES,
    ),
    (
        Some("tree_sitter_cpp"),
        "cpp",
        tree_sitter_cpp::LANGUAGE,
        tree_sitter_cpp::NODE_TYPES,
    ),
    (
        Some("tree_sitter_css"),
        "css",
        tree_sitter_css::LANGUAGE,
        tree_sitter_css::NODE_TYPES,
    ),
    (
        Some("tree_sitter_fortran"),
        "fortran",
        tree_sitter_fortran::LANGUAGE,
        tree_sitter_fortran::NODE_TYPES,
    ),
    (
        Some("tree_sitter_go"),
        "go",
        tree_sitter_go::LANGUAGE,
        tree_sitter_go::NODE_TYPES,
    ),
    (
        Some("tree_sitter_html"),
        "html",
        tree_sitter_html::LANGUAGE,
        tree_sitter_html::NODE_TYPES,
    ),
    (
        Some("tree_sitter_javascript"),
        "javascript",
        tree_sitter_javascript::LANGUAGE,
        tree_sitter_javascript::NODE_TYPES,
    ),
    (
        Some("tree_sitter_python"),
        "python",
        tree_sitter_python::LANGUAGE,
        tree_sitter_python::NODE_TYPES,
    ),
    (
        Some("tree_sitter_rust"),
        "rust",
        tree_sitter_rust::LANGUAGE,
        tree_sitter_rust::NODE_TYPES,
    ),
    (
        None,
        "tsx",
        tree_sitter_typescript::LANGUAGE_TSX,
        tree_sitter_typescript::TSX_NODE_TYPES,
    ),
    (
        Some("tree_sitter_typescript"),
        "typescript",
        tree_sitter_typescript::LANGUAGE_TYPESCRIPT,
        tree_sitter_typescript::TYPESCRIPT_NODE_TYPES,
    ),
    (
        Some("tree_sitter_wat"),
        "webassembly",
        crate::parser::wat::LANGUAGE,
        crate::parser::wat::NODE_TYPES,
    ),
];
pub(in crate::parser) fn lookup(profile: &LanguageProfile) -> Option<Grammar> {
    GRAMMARS
        .into_iter()
        .find(|(package, name, _, _)| {
            *package == Some(profile.grammar_package.as_str()) || *name == profile.language
        })
        .map(|(_, name, language, nodes)| Grammar {
            name,
            language,
            nodes,
        })
}
