use super::*;
impl RelationAllowlist {
    pub(in crate::syntax_materializer) fn from_meta(
        meta: &BTreeMap<String, String>,
    ) -> Result<Self, String> {
        let Some(encoded) = meta.get("ontology_relations") else {
            return Ok(Self::default());
        };
        let relation_specs: Vec<RelationSpecPayload> = serde_json::from_str(encoded)
            .map_err(|error| format!("invalid ontology_relations metadata: {error}"))?;
        let mut pairs_by_relation: HashMap<String, HashSet<(String, String)>> = HashMap::new();
        for relation in relation_specs {
            if relation.name.is_empty() {
                continue;
            }
            let pairs = pairs_by_relation.entry(relation.name).or_default();
            for source in &relation.source_types {
                for target in &relation.target_types {
                    pairs.insert((source.clone(), target.clone()));
                }
            }
        }
        Ok(Self {
            enabled: true,
            pairs_by_relation,
        })
    }
}
