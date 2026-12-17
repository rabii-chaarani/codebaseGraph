use super::*;
pub(super) fn finalize_directories(
    bundle_title: &str,
    concepts: &[Concept],
    directories: &mut BTreeMap<String, DirectoryDraft>,
) {
    let concept_titles = concepts
        .iter()
        .map(|concept| (concept.id.as_str(), concept.display_title()))
        .collect::<BTreeMap<_, _>>();

    for (path, draft) in directories.iter_mut() {
        if draft.title.is_none() {
            draft.title = Some(default_directory_title(path, bundle_title));
        }

        if draft.index_source == IndexSource::Synthetic {
            draft.body_markdown = synthesize_directory_body(path, draft, &concept_titles);
        }
    }
}

pub(super) fn build_directory_fragments(
    directories: &BTreeMap<String, DirectoryDraft>,
    fragments: &mut BTreeMap<String, BTreeSet<String>>,
) {
    for (path, draft) in directories {
        let parsed = parse_markdown(&draft.body_markdown);
        fragments.insert(path.clone(), parsed.fragments);
    }
}
