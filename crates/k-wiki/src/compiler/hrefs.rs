pub(super) fn extract_first_href(text: &str) -> Option<String> {
    extract_all_hrefs(text).into_iter().next()
}

pub(super) fn extract_all_hrefs(text: &str) -> Vec<String> {
    let mut hrefs = Vec::new();
    let mut remaining = text;
    while let Some(start) = remaining.find("](") {
        let candidate = &remaining[start + 2..];
        if let Some(end) = candidate.find(')') {
            hrefs.push(candidate[..end].to_string());
            remaining = &candidate[end + 1..];
        } else {
            break;
        }
    }
    hrefs
}
