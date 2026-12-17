pub(super) fn lookup(value: &str) -> Option<&'static str> {
    Some(match value {
        "arg" => "Parameter",
        "return_type" | "returns" => "ReturnType",
        "type" | "type_identifier" | "qualified_type" | "type_annotation" | "annotation" => {
            "TypeAnnotation"
        }
        "assignment" | "assignment_expression" => "Assignment",
        "call"
        | "call_expression"
        | "invocation_expression"
        | "call_statement"
        | "subroutine_call" => "CallExpression",
        "identifier" | "field_identifier" | "attribute" => "Reference",
        "string" | "integer" | "float" | "true" | "false" | "null" | "none" | "intrinsic_type" => {
            "Literal"
        }
        "if_statement" | "for_statement" | "while_statement" | "match_statement"
        | "switch_statement" => "ControlFlowBlock",
        "try_statement" | "except_clause" | "catch_clause" | "raise_statement"
        | "throw_statement" => "ExceptionFlow",
        _ => return None,
    })
}
