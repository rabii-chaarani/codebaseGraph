use super::*;
impl Draft {
    pub(super) fn finish(self, mut bundle: Bundle) -> Bundle {
        let Self {
            mut directories,
            concept_links,
            concept_fragments,
            logs,
        } = self;
        let mut directory_fragments = BTreeMap::new();
        let id = bundle.id.clone();
        add_directory_hierarchy(&mut directories);
        finalize_directories(&bundle.title, &bundle.concepts, &mut directories);
        build_directory_fragments(&directories, &mut directory_fragments);
        aggregate_logs(&mut bundle, &logs, &mut directories);
        resolve_bundle_links(
            &id,
            &mut bundle,
            &directories,
            &concept_links,
            &concept_fragments,
            &directory_fragments,
        );

        bundle.directories = directories
            .into_iter()
            .map(|(path, draft)| draft.into_directory(path))
            .collect();
        bundle.normalize();
        bundle
    }
}
