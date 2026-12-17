use super::*;
pub(super) fn lookup(value: &str) -> Option<&'static str> {
    Some(match value {
        "reference.import" | "reference.include" | "reference.require" | "reference.use"
        | "import" => "ImportDeclaration",
        "export" | "definition.export" => "ExportDeclaration",
        "reference.call" | "call" => "CallExpression",
        "entrypoint.api" | "endpoint" => "APIEndpoint",
        "route" => "Route",
        "doc.source" => "DocumentationSource",
        "literal" | "string" | "number" => "Literal",
        "control_flow" => "ControlFlowBlock",
        "exception" | "raises" | "handles" => "ExceptionFlow",
        _ => return prefix::lookup(value),
    })
}
