const GENERATED_PARTS: &[&str] = &[".astro", ".kwiki", ".scryer"];

pub(super) fn is_generated_path(relative: &str) -> bool {
    let parts = relative.split('/').collect::<Vec<_>>();
    parts.iter().enumerate().any(|(index, part)| {
        GENERATED_PARTS.contains(part) || (part.starts_with("dist-") && index + 1 < parts.len())
    })
}

pub(super) fn is_generated_directory(relative: &str) -> bool {
    relative
        .split('/')
        .any(|part| GENERATED_PARTS.contains(&part) || part.starts_with("dist-"))
}
