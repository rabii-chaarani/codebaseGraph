use super::*;
pub(super) fn new_page(
    request: CreatePageRequest,
    resolved: &ResolvedPageTarget,
) -> Result<String, AuthoringError> {
    let body = request
        .body_markdown
        .unwrap_or_else(|| default_page_body(request.title.as_deref(), &resolved.display_path));
    let frontmatter = PageFrontmatter {
        concept_type: request.concept_type,
        title: request.title,
        description: request.description,
        resource: request.resource,
        tags: request.tags,
        timestamp: request.timestamp,
        extensions: request.extensions,
    };
    render_document(
        &frontmatter::serialize_frontmatter(frontmatter, BTreeMap::new())?,
        &body,
    )
}
fn default_page_body(title: Option<&str>, path: &str) -> String {
    let heading = title
        .filter(|value| !value.trim().is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| default_title_from_path(path));
    format!("# {heading}\n")
}

fn default_title_from_path(path: &str) -> String {
    let stem = Path::new(path)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or(path);
    stem.split(['-', '_'])
        .filter(|segment| !segment.is_empty())
        .map(|segment| {
            let mut chars = segment.chars();
            let Some(first) = chars.next() else {
                return String::new();
            };
            let mut normalized = first.to_uppercase().collect::<String>();
            normalized.push_str(chars.as_str());
            normalized
        })
        .collect::<Vec<_>>()
        .join(" ")
}
