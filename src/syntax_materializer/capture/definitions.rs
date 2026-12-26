use super::*;
pub(super) fn lookup(value: &str) -> Option<&'static str> {
    Some(match value {
        "import_statement"
        | "import_from_statement"
        | "import_declaration"
        | "use_declaration"
        | "preproc_include"
        | "use_statement" => "ImportDeclaration",
        "export_statement" | "export_clause" | "export_declaration" => "ExportDeclaration",
        "class_definition"
        | "class_declaration"
        | "struct_item"
        | "interface_declaration"
        | "struct_specifier"
        | "union_specifier"
        | "enum_specifier"
        | "class_specifier"
        | "type_declaration" => "Class",
        _ => return expressions::lookup(value),
    })
}
