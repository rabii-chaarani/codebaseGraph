use super::*;
impl StagedNode {
    pub(in crate::search_index) fn field(&self, name: &str) -> &str {
        match name {
            "label" => &self.label,
            "path" => &self.path,
            "qualified_name" => &self.qualified_name,
            "summary" => &self.summary,
            "text" => &self.text,
            "tree_sitter_node_type" => &self.tree_sitter_node_type,
            _ => "",
        }
    }
}
