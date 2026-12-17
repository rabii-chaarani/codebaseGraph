use super::*;
pub(super) fn lookup(value: &str) -> Option<&'static str> {
    Some(match value {
        "definition.parameter" | "parameter" => "Parameter",
        "type.return" | "return_type" => "ReturnType",
        "type" | "type.annotation" | "reference.type" => "TypeAnnotation",
        "definition.type_alias" => "TypeAlias",
        "definition.macro" => "Symbol",
        "definition.constant" => "Constant",
        "definition.variable" => "Variable",
        "decorator" | "definition.decorator" => "Decorator",
        _ => return references::lookup(value),
    })
}
