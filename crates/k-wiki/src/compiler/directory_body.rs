use super::*;
pub(super) fn synthesize_directory_body(
    path: &str,
    draft: &DirectoryDraft,
    concept_titles: &BTreeMap<&str, &str>,
) -> String {
    let title = draft.title.clone().unwrap_or_default();
    let mut body = format!("# {title}\n");

    if !draft.child_directories.is_empty() {
        body.push_str("\n## Directories\n");
        for child in &draft.child_directories {
            body.push_str("- `");
            body.push_str(child);
            body.push_str("`\n");
        }
    }

    append_concepts(&mut body, draft, concept_titles);
    if path.is_empty() && draft.child_directories.is_empty() && draft.concept_ids.is_empty() {
        body.push('\n');
    }

    body
}
