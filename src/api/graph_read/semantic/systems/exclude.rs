use super::*;
impl File<'_> {
    pub(in super::super) fn excluded_system(&self, p: usize) -> bool {
        let node = &self.nodes[p];
        match node.kind {
            "function_definition" | "function_declaration" => node.parent != Some(0),
            "for_statement"
            | "for_range_loop"
            | "switch_statement"
            | "if_statement"
            | "while_statement"
            | "expression_switch_statement"
            | "type_switch_statement"
            | "select_statement"
            | "function_type"
            | "import_spec"
            | "type_spec"
            | "field_designator"
            | "keyed_element"
            | "defer_statement"
            | "go_statement"
            | "sizeof_expression"
            | "decltype"
            | "alignof_expression"
            | "noexcept_expression"
            | "requires_expression"
            | "attribute_specifier"
            | "enum_specifier" => true,
            kind => kind.starts_with("preproc_") || foreign_scope(kind),
        }
    }
}
pub(super) fn uncertain(kind: &str) -> bool {
    matches!(
        kind,
        "function_definition"
            | "function_declaration"
            | "variadic_parameter_declaration"
            | "optional_parameter_declaration"
            | "parameter_pack_expansion"
            | "const_spec"
            | "type_spec"
            | "type_parameter_list"
            | "using_declaration"
            | "template_declaration"
            | "alias_declaration"
            | "structured_binding_declarator"
            | "preproc_def"
            | "preproc_function_def"
            | "preproc_if"
            | "preproc_ifdef"
            | "catch_clause"
            | "enumerator"
            | "range_clause"
    )
}

fn foreign_scope(kind: &str) -> bool {
    matches!(
        kind,
        "func_literal"
            | "lambda_expression"
            | "method_declaration"
            | "namespace_definition"
            | "class_specifier"
            | "struct_specifier"
            | "qualified_identifier"
            | "abstract_function_declarator"
            | "type_descriptor"
            | "template_function"
    )
}

impl File<'_> {
    // Control-statement initializers have a smaller scope than the
    // surrounding block. Never collect them as siblings of later uses.
    pub(in super::super) fn isolated(&self, kind: &str) -> bool {
        rust_scope::isolated(kind)
            || (self.systems_language()
                && matches!(
                    kind,
                    "if_statement"
                        | "for_statement"
                        | "switch_statement"
                        | "expression_switch_statement"
                        | "type_switch_statement"
                        | "while_statement"
                        | "for_range_loop"
                        | "select_statement"
                        | "namespace_definition"
                ))
    }
}
