use super::LanguageProfile;

pub(super) fn python() -> LanguageProfile {
    LanguageProfile {
        language: "python".to_string(),
        suffixes: vec![".py".to_string()],
        grammar_package: "tree_sitter_python".to_string(),
        grammar_version: "tree_sitter_python@0.25.0".to_string(),
        root_node_types: vec!["module".to_string()],
    }
}
