use super::*;
impl SearchHitRow {
    pub(super) fn into_json(self, options: &GraphSearchRequest) -> serde_json::Value {
        let span = span_json(self.line_start, self.line_end);
        if options.detail == "slim" {
            return self.slim(span);
        }
        let mut payload = json!({
            "id": self.id,
            "type": self.node_type,
            "label": self.label,
            "layer": self.layer,
            "qualified_name": self.qualified_name,
            "path": self.path,
            "span": span,
            "score": self.score,
            "rank_score": self.rank_score,
            "score_components": {
                "fts": self.score,
                "lexical": lexical_score(&options.query, &self),
                "entity": entity_priority_score(&self.node_type),
            },
            "summary": self.summary,
            "context": [],
        });
        if payload["layer"] == "syntax" {
            payload["grammar_version"] = json!(self.grammar_version);
            payload["tree_sitter_node_type"] = json!(self.tree_sitter_node_type);
        }
        payload
    }
    fn slim(self, span: serde_json::Value) -> serde_json::Value {
        let mut payload = json!({
            "id": self.id,
            "type": self.node_type,
            "label": self.label,
            "layer": self.layer,
            "rank_score": self.rank_score,
        });
        if !self.path.is_empty() {
            payload["path"] = json!(self.path);
        }
        if !span.as_object().is_none_or(serde_json::Map::is_empty) {
            payload["span"] = span;
        }
        if !self.summary.is_empty() && self.summary != self.label {
            payload["summary"] = json!(self.summary);
        }
        if payload["layer"] == "syntax" {
            payload["grammar_version"] = json!(self.grammar_version);
            payload["tree_sitter_node_type"] = json!(self.tree_sitter_node_type);
        }
        payload
    }
}
