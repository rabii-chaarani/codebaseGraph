use super::*;
pub(super) fn frontmatter_key_lines(
    frontmatter: &str,
    start_line: usize,
) -> BTreeMap<String, usize> {
    let mut key_lines = BTreeMap::new();
    for (index, raw_line) in frontmatter.lines().enumerate() {
        let trimmed = raw_line.trim_end_matches('\r');
        if trimmed.trim().is_empty()
            || trimmed.starts_with('#')
            || raw_line.starts_with(' ')
            || raw_line.starts_with('\t')
            || raw_line.starts_with('-')
        {
            continue;
        }
        let Some((key, _)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim().trim_matches('"').trim_matches('\'');
        if !key.is_empty() {
            key_lines
                .entry(key.to_owned())
                .or_insert(start_line + index);
        }
    }
    key_lines
}
