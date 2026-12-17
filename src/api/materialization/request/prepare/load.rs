use super::*;
impl<'a> Inputs<'a> {
    pub(in crate::api::materialization::request) fn load(
        options: &'a MaterializeOptions,
    ) -> Result<Self, String> {
        let source_root = resolved_source_root(options)?;
        let paths = RepoPaths::derive(&source_root);
        let db_path = options.db.clone().unwrap_or_else(|| paths.db_path.clone());
        let (previous_manifest, rules) = configured::resolve(options, &paths)?;
        let ignore_patterns = read_codebase_graph_ignore(&source_root)?;
        let candidate_paths = candidates::select(&source_root, options)?;
        let limits = limits::resolve(options, &rules)?;
        Ok(Self {
            options,
            paths,
            source_root,
            db_path,
            previous_manifest,
            rules,
            ignore_patterns,
            candidate_paths,
            limits,
        })
    }
}
