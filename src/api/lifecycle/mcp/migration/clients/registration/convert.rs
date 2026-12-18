use super::*;
pub(super) fn convert(
    adapter: &str,
    text: &str,
    d: &McpServerDescriptor,
    url: &str,
) -> Result<Option<String>, String> {
    let mut legacy = d.clone();
    legacy.name = "codebase_graph".into();
    let first = formats::migrate(adapter, text, d, url)?;
    if first.as_ref().is_some_and(|updated| !updated.contains(url)) {
        return Ok(first);
    }
    let second = formats::migrate(adapter, first.as_deref().unwrap_or(text), &legacy, url)?;
    Ok(second.or(first))
}
