use super::captures::{c_family_mappings, mapping, mapping_with_context, webassembly_mappings};
use super::LanguageProfile;

pub(super) fn webassembly() -> LanguageProfile {
    LanguageProfile {
        language: "webassembly".to_string(),
        suffixes: vec![".wat".to_string()],
        grammar_package: "tree_sitter_wat".to_string(),
        grammar_version: "tree_sitter_wat@0.1.0+e3769473".to_string(),
        root_node_types: vec!["root".to_string()],
        capture_mappings: webassembly_mappings(),
    }
}

pub(super) fn rust() -> LanguageProfile {
    LanguageProfile {
        language: "rust".to_string(),
        suffixes: vec![".rs".to_string()],
        grammar_package: "tree_sitter_rust".to_string(),
        grammar_version: "tree_sitter_rust@0.24.2".to_string(),
        root_node_types: vec!["source_file".to_string()],
        capture_mappings: vec![
            mapping("definition.struct", &["struct_item"], "Class"),
            mapping_with_context(
                "definition.method",
                &["function_item"],
                "Method",
                "inside impl",
            ),
            mapping("definition.function", &["function_item"], "Function"),
            mapping("reference.use", &["use_declaration"], "ImportDeclaration"),
            mapping("reference.call", &["call_expression"], "CallExpression"),
            mapping("reference.call", &["macro_invocation"], "CallExpression"),
        ],
    }
}

pub(super) fn go() -> LanguageProfile {
    LanguageProfile {
        language: "go".to_string(),
        suffixes: vec![".go".to_string()],
        grammar_package: "tree_sitter_go".to_string(),
        grammar_version: "tree_sitter_go@0.25.0".to_string(),
        root_node_types: vec!["source_file".to_string()],
        capture_mappings: vec![
            mapping("definition.package", &["package_clause"], "Module"),
            mapping("definition.function", &["function_declaration"], "Function"),
            mapping("definition.method", &["method_declaration"], "Method"),
            mapping(
                "reference.import",
                &["import_declaration"],
                "ImportDeclaration",
            ),
            mapping("reference.call", &["call_expression"], "CallExpression"),
        ],
    }
}

pub(super) fn c() -> LanguageProfile {
    LanguageProfile {
        language: "c".to_string(),
        suffixes: vec![".c".to_string(), ".h".to_string()],
        grammar_package: "tree_sitter_c".to_string(),
        grammar_version: "tree_sitter_c@0.24.2".to_string(),
        root_node_types: vec!["translation_unit".to_string()],
        capture_mappings: c_family_mappings(),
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
        capture_mappings: c_family_mappings(),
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
        capture_mappings: vec![
            mapping("definition.module", &["module"], "Module"),
            mapping("definition.function", &["program"], "Function"),
            mapping("definition.function", &["subroutine"], "Function"),
            mapping("definition.function", &["function"], "Function"),
            mapping("reference.use", &["use_statement"], "ImportDeclaration"),
            mapping("reference.call", &["subroutine_call"], "CallExpression"),
            mapping("reference.call", &["call_expression"], "CallExpression"),
        ],
    }
}
