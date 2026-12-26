pub(super) fn normalize_source_path(path: &str) -> String {
    let mut parts = Vec::<String>::new();
    for part in path.replace('\\', "/").split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        parts.push(part.to_string());
    }
    parts.join("/")
}

pub(super) fn concept_id_from_source_path(path: &str) -> String {
    path.strip_suffix(".md").unwrap_or(path).to_string()
}

pub(super) fn reserved_document_directory(path: &str) -> String {
    parent_directory(&normalize_source_path(path))
}
pub(super) fn parent_directory(path: &str) -> String {
    match path.rsplit_once('/') {
        Some((parent, _)) => parent.to_string(),
        None => String::new(),
    }
}
