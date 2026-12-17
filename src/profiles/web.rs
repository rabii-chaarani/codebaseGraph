use super::captures::{javascript_mappings, typescript_mappings};
use super::LanguageProfile;

pub(super) fn css() -> LanguageProfile {
    LanguageProfile {
        language: "css".to_string(),
        suffixes: vec![".css".to_string()],
        grammar_package: "tree_sitter_css".to_string(),
        grammar_version: "tree_sitter_css@0.25.0".to_string(),
        root_node_types: vec!["stylesheet".to_string()],
        capture_mappings: Vec::new(),
    }
}

pub(super) fn typescript() -> LanguageProfile {
    LanguageProfile {
        language: "typescript".to_string(),
        suffixes: vec![".ts".to_string(), ".mts".to_string(), ".cts".to_string()],
        grammar_package: "tree_sitter_typescript".to_string(),
        grammar_version: "tree_sitter_typescript@0.23.2".to_string(),
        root_node_types: vec!["program".to_string()],
        capture_mappings: typescript_mappings(),
    }
}

pub(super) fn tsx() -> LanguageProfile {
    LanguageProfile {
        language: "tsx".to_string(),
        suffixes: vec![".tsx".to_string()],
        grammar_package: "tree_sitter_typescript".to_string(),
        grammar_version: "tree_sitter_typescript@0.23.2".to_string(),
        root_node_types: vec!["program".to_string()],
        capture_mappings: typescript_mappings(),
    }
}

pub(super) fn javascript() -> LanguageProfile {
    LanguageProfile {
        language: "javascript".to_string(),
        suffixes: vec![
            ".js".to_string(),
            ".jsx".to_string(),
            ".mjs".to_string(),
            ".cjs".to_string(),
        ],
        grammar_package: "tree_sitter_javascript".to_string(),
        grammar_version: "tree_sitter_javascript@0.25.0".to_string(),
        root_node_types: vec!["program".to_string()],
        capture_mappings: javascript_mappings(),
    }
}

pub(super) fn html() -> LanguageProfile {
    LanguageProfile {
        language: "html".to_string(),
        suffixes: vec![".html".to_string(), ".htm".to_string()],
        grammar_package: "tree_sitter_html".to_string(),
        grammar_version: "tree_sitter_html@0.23.2".to_string(),
        root_node_types: vec!["document".to_string()],
        capture_mappings: Vec::new(),
    }
}
