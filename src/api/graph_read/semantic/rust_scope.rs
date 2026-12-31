use super::*;

impl File<'_> {
    pub(super) fn excluded_scope(&self, p: usize) -> bool {
        let node = &self.nodes[p];
        if self.systems_language() {
            return self.excluded_system(p);
        }
        if self.language != "rust" {
            return lexical::excluded(node.kind);
        }
        match node.kind {
            "function_item" => node.parent != Some(0),
            "impl_item" | "trait_item" | "closure_expression" | "async_block" | "gen_block"
            | "const_block" | "match_arm" | "for_expression" | "while_expression"
            | "if_expression" | "macro_invocation" | "token_tree" | "scoped_identifier"
            | "use_declaration" | "mod_item" | "const_item" | "static_item" | "function_type"
            | "struct_expression" | "type_arguments" => true,
            kind => is_non_value(kind),
        }
    }
}
// Parameters of expressions and signatures are private to their owner.
pub(super) fn isolated(kind: &str) -> bool {
    lex_scan::scope_kind(kind)
        || matches!(
            kind,
            "closure_expression"
                | "func_literal"
                | "lambda_expression"
                | "method_declaration"
                | "struct_specifier"
                | "class_specifier"
                | "impl_item"
                | "trait_item"
                | "mod_item"
                | "enum_item"
                | "arrow_function"
                | "function_expression"
                | "function_type"
                | "constructor_type"
                | "method_definition"
                | "method_signature"
                | "type_annotation"
                | "type_alias_declaration"
                | "interface_declaration"
        )
}

fn is_non_value(kind: &str) -> bool {
    matches!(
        kind,
        "enum_item"
            | "struct_item"
            | "union_item"
            | "type_item"
            | "attribute_item"
            | "inner_attribute_item"
            | "label"
            | "lifetime"
    )
}
