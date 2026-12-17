use super::*;
impl NativeBuilder {
    pub(in crate::syntax_materializer) fn new(
        meta: BTreeMap<String, String>,
    ) -> Result<Self, String> {
        let relation_allowlist = RelationAllowlist::from_meta(&meta)?;
        Ok(Self {
            path: meta.get("path").cloned().unwrap_or_default(),
            language: meta.get("language").cloned().unwrap_or_default(),
            grammar_version: meta
                .get("grammar_version")
                .filter(|version| !version.trim().is_empty())
                .cloned(),
            source_root: meta.get("source_root").cloned().unwrap_or_default(),
            repository_label: meta
                .get("repository_label")
                .cloned()
                .unwrap_or_else(|| "repository".to_string()),
            nodes: HashMap::new(),
            edges: HashMap::new(),
            symbols_by_name: HashMap::new(),
            relation_allowlist,
        })
    }
}
