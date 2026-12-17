use super::*;
impl SearchHitRow {
    pub(super) fn from_row(
        row: &[Value],
        node_type: String,
        score: f64,
        index_order: usize,
        layer: String,
    ) -> Self {
        Self {
            id: value_to_string(row.first()),
            node_type,
            label: value_to_string(row.get(1)),
            qualified_name: value_to_string(row.get(2)),
            path: value_to_string(row.get(3)),
            line_start: value_to_i64(row.get(4)),
            line_end: value_to_i64(row.get(5)),
            summary: value_to_string(row.get(6)),
            grammar_version: value_to_string(row.get(7)),
            tree_sitter_node_type: value_to_string(row.get(8)),
            score,
            rank_score: 0.0,
            index_order,
            layer,
        }
    }
}
