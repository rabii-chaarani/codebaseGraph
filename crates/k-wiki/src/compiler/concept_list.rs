use super::*;
pub(super) fn append_concepts(
    body: &mut String,
    draft: &DirectoryDraft,
    concept_titles: &BTreeMap<&str, &str>,
) {
    if !draft.concept_ids.is_empty() {
        body.push_str("\n## Concepts\n");
        for concept_id in &draft.concept_ids {
            body.push_str("- `");
            body.push_str(concept_id);
            body.push('`');
            if let Some(title) = concept_titles.get(concept_id.as_str()) {
                if *title != concept_id {
                    body.push_str(" — ");
                    body.push_str(title);
                }
            }
            body.push('\n');
        }
    }
}
