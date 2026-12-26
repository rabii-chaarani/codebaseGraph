use super::*;
pub(super) fn encode_path_segments(path: &str) -> Result<Vec<String>, RenderError> {
    split_logical_path(path)?
        .into_iter()
        .map(|segment| encode_segment(&segment))
        .collect()
}

pub(super) fn split_logical_path(path: &str) -> Result<Vec<String>, RenderError> {
    let mut parts = Vec::new();
    for segment in path.split('/') {
        if segment.is_empty() {
            continue;
        }
        validate_logical_segment(segment)?;
        parts.push(segment.to_owned());
    }
    Ok(parts)
}

pub(super) fn concept_parent_path(concept_id: &str) -> String {
    let mut segments = concept_id
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>();
    if segments.len() <= 1 {
        String::new()
    } else {
        segments.pop();
        segments.join("/")
    }
}

pub(super) fn display_directory_path(path: &str) -> String {
    if path.is_empty() {
        "Bundle root".to_owned()
    } else {
        path.replace('/', " / ")
    }
}
