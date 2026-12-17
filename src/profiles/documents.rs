use super::captures::mapping;
use super::LanguageProfile;

pub(super) fn python() -> LanguageProfile {
    LanguageProfile {
        language: "python".to_string(),
        suffixes: vec![".py".to_string()],
        grammar_package: "tree_sitter_python".to_string(),
        grammar_version: "tree_sitter_python@0.25.0".to_string(),
        root_node_types: vec!["module".to_string()],
        capture_mappings: vec![
            mapping("definition.class", &["class_definition"], "Class"),
            mapping("definition.function", &["function_definition"], "Function"),
            mapping(
                "reference.import",
                &["import_statement", "import_from_statement"],
                "ImportDeclaration",
            ),
            mapping("reference.call", &["call"], "CallExpression"),
        ],
    }
}

pub(super) fn markdown() -> LanguageProfile {
    LanguageProfile {
        language: "markdown".to_string(),
        suffixes: vec![".md".to_string(), ".mdx".to_string()],
        grammar_package: String::new(),
        grammar_version: "builtin-markdown@1".to_string(),
        root_node_types: vec!["Module".to_string()],
        capture_mappings: vec![
            mapping(
                "doc.source",
                &["DocumentationSource"],
                "DocumentationSource",
            ),
            mapping("doc.chunk", &["DocumentationChunk"], "DocumentationChunk"),
        ],
    }
}
