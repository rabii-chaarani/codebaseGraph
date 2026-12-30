use super::LanguageProfile;

pub(super) fn webassembly() -> LanguageProfile {
    LanguageProfile {
        language: "webassembly".to_string(),
        suffixes: vec![".wat".to_string()],
        grammar_package: "tree_sitter_wat".to_string(),
        grammar_version: "tree_sitter_wat@0.1.0+e3769473".to_string(),
        root_node_types: vec!["root".to_string()],
    }
}

pub(super) fn rust() -> LanguageProfile {
    LanguageProfile {
        language: "rust".to_string(),
        suffixes: vec![".rs".to_string()],
        grammar_package: "tree_sitter_rust".to_string(),
        grammar_version: "tree_sitter_rust@0.24.2".to_string(),
        root_node_types: vec!["source_file".to_string()],
    }
}

pub(super) fn go() -> LanguageProfile {
    LanguageProfile {
        language: "go".to_string(),
        suffixes: vec![".go".to_string()],
        grammar_package: "tree_sitter_go".to_string(),
        grammar_version: "tree_sitter_go@0.25.0".to_string(),
        root_node_types: vec!["source_file".to_string()],
    }
}

pub(super) fn c() -> LanguageProfile {
    LanguageProfile {
        language: "c".to_string(),
        suffixes: vec![".c".to_string(), ".h".to_string()],
        grammar_package: "tree_sitter_c".to_string(),
        grammar_version: "tree_sitter_c@0.24.2".to_string(),
        root_node_types: vec!["translation_unit".to_string()],
    }
}

pub(super) fn cpp() -> LanguageProfile {
    LanguageProfile {
        language: "cpp".to_string(),
        suffixes: vec![
            ".cc".to_string(),
            ".cpp".to_string(),
            ".cxx".to_string(),
            ".hpp".to_string(),
            ".hh".to_string(),
        ],
        grammar_package: "tree_sitter_cpp".to_string(),
        grammar_version: "tree_sitter_cpp@0.23.4".to_string(),
        root_node_types: vec!["translation_unit".to_string()],
    }
}

pub(super) fn fortran() -> LanguageProfile {
    LanguageProfile {
        language: "fortran".to_string(),
        suffixes: vec![
            ".f".to_string(),
            ".f90".to_string(),
            ".f95".to_string(),
            ".for".to_string(),
        ],
        grammar_package: "tree_sitter_fortran".to_string(),
        grammar_version: "tree_sitter_fortran@0.6.0".to_string(),
        root_node_types: vec!["translation_unit".to_string()],
    }
}
