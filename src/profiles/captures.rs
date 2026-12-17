use super::CaptureMapping;

pub(super) fn typescript_mappings() -> Vec<CaptureMapping> {
    vec![
        mapping(
            "definition.class",
            &["class_declaration", "abstract_class_declaration"],
            "Class",
        ),
        mapping("definition.interface", &["interface_declaration"], "Class"),
        mapping("definition.enum", &["enum_declaration"], "Class"),
        mapping(
            "definition.type_alias",
            &["type_alias_declaration"],
            "TypeAlias",
        ),
        script_function(),
        mapping(
            "definition.method",
            &[
                "method_definition",
                "method_signature",
                "abstract_method_signature",
            ],
            "Method",
        ),
        script_import(),
        mapping("reference.call", &["call_expression"], "CallExpression"),
    ]
}

pub(super) fn javascript_mappings() -> Vec<CaptureMapping> {
    vec![
        mapping("definition.class", &["class_declaration"], "Class"),
        script_function(),
        mapping("definition.method", &["method_definition"], "Method"),
        script_import(),
        mapping("reference.call", &["call_expression"], "CallExpression"),
    ]
}

pub(super) fn webassembly_mappings() -> Vec<CaptureMapping> {
    vec![
        mapping_with_context("definition.module", &["module"], "Module", "has name"),
        named_function(),
        mapping_with_context(
            "definition.type_alias",
            &["type_def"],
            "TypeAlias",
            "has name",
        ),
        mapping(
            "reference.import",
            &["module_field_import"],
            "ImportDeclaration",
        ),
        mapping(
            "definition.export",
            &["module_field_export", "export"],
            "ExportDeclaration",
        ),
        mapping_with_context(
            "reference.call",
            &["plain_instr"],
            "CallExpression",
            "has function",
        ),
    ]
}

pub(super) fn c_family_mappings() -> Vec<CaptureMapping> {
    vec![
        mapping("definition.function", &["function_definition"], "Function"),
        mapping_with_context(
            "definition.function",
            &["declaration"],
            "Function",
            "function declarator",
        ),
        mapping("definition.struct", &["struct_specifier"], "Class"),
        mapping("definition.union", &["union_specifier"], "Class"),
        mapping("definition.enum", &["enum_specifier"], "Class"),
        mapping("definition.class", &["class_specifier"], "Class"),
        mapping(
            "reference.include",
            &["preproc_include"],
            "ImportDeclaration",
        ),
        mapping("reference.call", &["call_expression"], "CallExpression"),
    ]
}

pub(super) fn mapping(
    capture_name: &str,
    parser_node_types: &[&str],
    target_node_type: &str,
) -> CaptureMapping {
    mapping_with_context(capture_name, parser_node_types, target_node_type, "")
}

pub(super) fn mapping_with_context(
    capture_name: &str,
    parser_node_types: &[&str],
    target_node_type: &str,
    context_rule: &str,
) -> CaptureMapping {
    CaptureMapping {
        capture_name: capture_name.to_string(),
        parser_node_types: parser_node_types
            .iter()
            .map(|item| item.to_string())
            .collect(),
        target_node_type: target_node_type.to_string(),
        relation_types: Vec::new(),
        context_rule: context_rule.to_string(),
        construct: String::new(),
    }
}

fn script_function() -> CaptureMapping {
    mapping(
        "definition.function",
        &["function_declaration", "generator_function_declaration"],
        "Function",
    )
}

fn script_import() -> CaptureMapping {
    mapping(
        "reference.import",
        &["import_statement"],
        "ImportDeclaration",
    )
}

fn named_function() -> CaptureMapping {
    mapping_with_context(
        "definition.function",
        &["module_field_func"],
        "Function",
        "has name",
    )
}
