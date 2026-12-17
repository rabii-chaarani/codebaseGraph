pub(super) fn default_directory_title(path: &str, bundle_title: &str) -> String {
    if path.is_empty() {
        return bundle_title.to_string();
    }

    path.split('/')
        .next_back()
        .unwrap_or(path)
        .split(['-', '_'])
        .filter(|segment| !segment.is_empty())
        .map(title_case_word)
        .collect::<Vec<_>>()
        .join(" ")
}

pub(super) fn title_case_word(word: &str) -> String {
    let mut chars = word.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut title = first.to_uppercase().collect::<String>();
    title.push_str(&chars.as_str().to_lowercase());
    title
}
