/// Pinned producer table spellings. Classification selects a parser only;
/// recognized origin additionally requires full bundle/source association.
const NODES: [&str; 37] = [
    "APIEndpoint",
    "Assignment",
    "CallExpression",
    "Class",
    "ClassAttribute",
    "Component",
    "Constant",
    "ControlFlowBlock",
    "Decorator",
    "Dependency",
    "DocumentationChunk",
    "DocumentationSource",
    "ExceptionFlow",
    "ExportDeclaration",
    "Expression",
    "File",
    "Function",
    "ImportDeclaration",
    "InstanceAttribute",
    "Literal",
    "Method",
    "Module",
    "Parameter",
    "Property",
    "Query",
    "Reference",
    "Repository",
    "ReturnType",
    "Route",
    "Scope",
    "SecretRef",
    "SourceRoot",
    "Symbol",
    "SyntaxCapture",
    "TypeAlias",
    "TypeAnnotation",
    "Variable",
];
pub(super) const EDGES: [&str; 25] = [
    "Assigns",
    "Calls",
    "Contains",
    "Declares",
    "DecoratedBy",
    "Defines",
    "DependsOn",
    "DerivedFrom",
    "Documents",
    "EvidencedBy",
    "ExecutesQuery",
    "Exports",
    "Exposes",
    "Handles",
    "HasParameter",
    "HasReturnType",
    "HasScope",
    "HasTypeAnnotation",
    "Imports",
    "Raises",
    "References",
    "ResolvesTo",
    "RoutesTo",
    "SyntaxChild",
    "UsesSecret",
];
pub(in crate::storage::maintenance::legacy::staging) fn table_name(
    index: u8,
) -> Option<&'static str> {
    if index < 37 {
        NODES.get(index as usize).copied()
    } else {
        EDGES.get(usize::from(index) - 37).copied()
    }
}
pub(super) fn stem_equal(raw: &[u8], table: &str) -> bool {
    raw.len() == table.len()
        && raw
            .iter()
            .zip(table.bytes())
            .all(|(a, b)| *a == b.to_ascii_lowercase())
}

pub(super) fn table_index(stem: &[u8]) -> Option<u8> {
    NODES
        .iter()
        .chain(&EDGES)
        .position(|name| stem_equal(stem, name))
        .map(|i| i as u8)
}

pub(in crate::storage::maintenance::legacy::staging) fn is_edge_table(table: &str) -> bool {
    EDGES.contains(&table)
}
