use super::*;
impl CoordinatedRefresh {
    pub(super) fn partition(
        &self,
        paths: BTreeSet<String>,
    ) -> (Vec<String>, Vec<RepositoryChange>) {
        let mut graph_paths = BTreeSet::new();
        let mut wiki_changes = BTreeSet::new();

        for path in paths {
            if is_generated_path(&path) {
                continue;
            }

            if let Some((bundle, relative_path)) = self.bundle_path(&path) {
                wiki_changes.insert((bundle.bundle_id.clone(), relative_path.to_string()));
                if is_markdown(relative_path) {
                    graph_paths.insert(path);
                }
            } else {
                graph_paths.insert(path);
            }
        }

        (
            graph_paths.into_iter().collect(),
            wiki_changes
                .into_iter()
                .map(|(bundle_id, path)| RepositoryChange { bundle_id, path })
                .collect(),
        )
    }

    fn bundle_path<'a>(&'a self, path: &'a str) -> Option<(&'a WatchedBundle, &'a str)> {
        self.bundles.iter().find_map(|bundle| {
            path.strip_prefix(&bundle.root)
                .and_then(|relative| relative.strip_prefix('/'))
                .filter(|relative| !relative.is_empty())
                .map(|relative| (bundle, relative))
        })
    }
}

fn is_generated_path(path: &str) -> bool {
    matches!(
        path.split('/').next(),
        Some(".git" | ".codebaseGraph" | ".kwiki" | "target")
    )
}

fn is_markdown(path: &str) -> bool {
    Path::new(path)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| matches!(extension.to_ascii_lowercase().as_str(), "md" | "mdx"))
}
