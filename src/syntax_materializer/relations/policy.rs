use super::*;
impl RelationAllowlist {
    pub(in crate::syntax_materializer) fn allows(
        &self,
        edge_type: &str,
        source: &str,
        target: &str,
    ) -> bool {
        if !self.enabled {
            return default_relation_allowed(edge_type, source, target);
        }
        self.pairs_by_relation
            .get(edge_type)
            .is_some_and(|pairs| pairs.contains(&(source.to_string(), target.to_string())))
    }
}
