use super::*;
mod json_entry;
#[cfg(test)]
mod tests;

pub(in crate::api::lifecycle::mcp) fn migrate(
    adapter: &str,
    text: &str,
    d: &McpServerDescriptor,
    url: &str,
) -> Result<Option<String>, String> {
    match adapter {
        "codex" => codex_entry(text, d, url),
        "hermes" => hermes_entry(text, d, url),
        _ => json_entry::convert(adapter, text, d, url),
    }
}

fn codex_entry(text: &str, d: &McpServerDescriptor, url: &str) -> Result<Option<String>, String> {
    let Some(block) = find_toml_block(text, &d.name) else {
        return Ok(None);
    };
    let patch = codex::codex_toml_block(d);
    if block.trim_end() == patch.trim_end() {
        return Ok(None);
    }
    let old = format!(
        "[mcp_servers.{}]\nurl = \"{}\"\nstartup_timeout_sec = 60",
        d.name, url
    );
    if block.trim_end() != old || text.matches(&format!("[mcp_servers.{}]", d.name)).count() != 1 {
        return Err(format!("Unrecognized Codex entry for {}", d.name));
    }
    Ok(Some(upsert_toml_block(text, &d.name, &patch).0))
}

fn hermes_entry(text: &str, d: &McpServerDescriptor, url: &str) -> Result<Option<String>, String> {
    let (mut entries, block) = parse_hermes_endpoint_entries(text)?;
    let Some(entry) = entries.get(&d.name) else {
        return Ok(None);
    };
    let desired = ManagedHermesEndpoint::Stdio(model::descriptor_signature(d));
    if *entry == desired {
        return Ok(None);
    }
    let expected = ManagedHermesEndpoint::Http {
        url: url.to_owned(),
    };
    let current = hermes_yaml_block_from_endpoint_entries(&entries);
    if *entry != expected || block.as_deref() != Some(current.trim_end()) {
        return Err(format!("Unrecognized Hermes entry for {}", d.name));
    }
    entries.insert(d.name.clone(), desired);
    Ok(Some(
        upsert_marked_block(text, &hermes_yaml_block_from_endpoint_entries(&entries)).0,
    ))
}
