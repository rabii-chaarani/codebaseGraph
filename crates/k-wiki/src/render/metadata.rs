use super::*;
pub(super) fn render_concept_metadata(concept: &Concept) -> String {
    let mut rows = vec![
        (
            "Concept id".to_owned(),
            format!("<code>{}</code>", escape_html(&concept.id)),
        ),
        ("Type".to_owned(), escape_html(&concept.concept_type)),
    ];

    add_tags(&mut rows, concept);
    if let Some(timestamp) = &concept.timestamp {
        rows.push(("Timestamp".to_owned(), escape_html(timestamp)));
    }

    if let Some(resource) = &concept.resource {
        rows.push(("Resource".to_owned(), escape_html(resource)));
    }

    add_extensions(&mut rows, concept);
    render_metadata_section("Metadata", &rows)
}

pub(super) fn add_tags(rows: &mut Vec<(String, String)>, concept: &Concept) {
    if !concept.tags.is_empty() {
        rows.push((
            "Tags".to_owned(),
            concept
                .tags
                .iter()
                .map(|tag| format!("<code>{}</code>", escape_html(tag)))
                .collect::<Vec<_>>()
                .join(" "),
        ));
    }
}
pub(super) fn add_extensions(rows: &mut Vec<(String, String)>, concept: &Concept) {
    if !concept.extensions.is_empty() {
        let extensions = concept
            .extensions
            .iter()
            .map(|(key, value)| {
                format!(
                    "<li><code>{}</code>: {}</li>",
                    escape_html(key),
                    escape_html(&value.to_string())
                )
            })
            .collect::<Vec<_>>()
            .join("");
        rows.push((
            "Extensions".to_owned(),
            format!("<ul class=\"extension-list\">{extensions}</ul>"),
        ));
    }
}
