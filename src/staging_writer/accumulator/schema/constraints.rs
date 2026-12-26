use super::*;
impl RelationConstraints {
    pub(in crate::staging_writer::accumulator) fn from_declared_schema() -> Self {
        let Ok(schema) =
            serde_json::from_str::<Value>(include_str!("../../../../assets/graph_schema.json"))
        else {
            return Self::default();
        };

        Self::from_schema(&schema)
    }
    pub(super) fn from_schema(schema: &Value) -> Self {
        let pairs_by_relation = schema
            .get("relation_types")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|relation| {
                let name = relation.get("name").and_then(Value::as_str)?.to_string();
                let source_types = json_string_set(relation, "source_types");
                let target_types = json_string_set(relation, "target_types");
                if source_types.is_empty() || target_types.is_empty() {
                    return None;
                }
                Some((name, (source_types, target_types)))
            })
            .collect();
        Self { pairs_by_relation }
    }

    pub(in crate::staging_writer::accumulator) fn allows(
        &self,
        relation: &str,
        source_type: &str,
        target_type: &str,
    ) -> bool {
        self.pairs_by_relation
            .get(relation)
            .is_none_or(|(sources, targets)| {
                sources.contains(source_type) && targets.contains(target_type)
            })
    }
}

fn json_string_set(value: &Value, key: &str) -> BTreeSet<String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}
