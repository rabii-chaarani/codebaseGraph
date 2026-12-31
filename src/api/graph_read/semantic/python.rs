use super::*;
use binding::name;
pub(super) type Candidate = std::result::Result<Option<(usize, &'static str)>, ResolutionStatus>;

// These forms may bind names or change visibility beyond the simple scope rules.
pub(super) fn complex(kind: &str) -> bool {
    matches!(
        kind,
        "class_definition"
            | "type"
            | "lambda"
            | "global_statement"
            | "nonlocal_statement"
            | "list_comprehension"
            | "set_comprehension"
            | "dictionary_comprehension"
            | "generator_expression"
            | "import_statement"
            | "import_from_statement"
            | "future_import_statement"
            | "for_statement"
            | "with_statement"
            | "except_clause"
            | "named_expression"
            | "augmented_assignment"
            | "match_statement"
            | "delete_statement"
            | "type_alias_statement"
            | "type_parameter"
            | "decorated_definition"
    )
}
impl File<'_> {
    pub(super) fn candidate(&self, i: usize, wanted: &str) -> Candidate {
        let node = &self.nodes[i];
        if node.kind == "import_from_statement" {
            return self.import_binding(i, wanted);
        }
        if complex(node.kind) {
            return Err(Unsupported);
        }
        match node.kind {
            "function_definition" if self.binds_in_header(i) => Err(Unsupported),
            "function_definition" => self.test_name(i + 1, wanted, "function"),
            "assignment" => self.test_name(i + 1, wanted, "assignment"),
            _ if self.parent_kind(i) == "parameters" => self.test_name(i, wanted, "parameter"),
            _ => Ok(None),
        }
    }

    fn test_name(&self, i: usize, wanted: &str, kind: &'static str) -> Candidate {
        let text = self.nodes.get(i).and_then(name).ok_or(Unsupported)?;
        Ok((text == wanted).then_some((i, kind)))
    }
}
