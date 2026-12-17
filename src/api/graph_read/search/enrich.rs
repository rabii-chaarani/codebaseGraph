use super::*;
impl SearchHitRow {
    pub(super) fn context_payload(
        self,
        db_path: &Path,
        options: &GraphSearchRequest,
    ) -> Result<serde_json::Value, String> {
        let context = if options.context_limit > 0 && options.budget > 0 {
            execute_graph_context(db_path, &self.id, &self.node_type, options)?
        } else {
            Vec::new()
        };
        let mut payload = self.into_json(options);
        if payload
            .get("context")
            .and_then(serde_json::Value::as_array)
            .is_some()
        {
            payload["context"] = serde_json::Value::Array(context);
        }
        Ok(payload)
    }
}
