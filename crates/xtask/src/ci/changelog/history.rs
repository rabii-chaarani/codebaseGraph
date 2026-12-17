pub(super) fn headers(text: &str) -> Vec<(usize, usize)> {
    let mut result = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.strip_suffix('\n').unwrap_or(line).starts_with("## [") {
            result.push((offset, offset + line.len()));
        }
        offset += line.len();
    }
    result
}

fn header_title_version(heading: &str) -> Option<&str> {
    let line = heading.lines().next()?;
    line.strip_prefix("## [")?
        .split_once(']')
        .map(|(version, _)| version)
}

pub(super) fn verify(
    head: &str,
    headers: &[(usize, usize)],
    old_history: &str,
    version: &str,
) -> Result<(), ()> {
    let previous_start = headers[1].0;
    if old_history != &head[previous_start..]
        || head[headers[0].1..previous_start].trim().is_empty()
    {
        return Err(());
    }
    if headers[1..]
        .iter()
        .any(|(start, end)| header_title_version(&head[*start..*end]) == Some(version))
    {
        return Err(());
    }
    Ok(())
}
