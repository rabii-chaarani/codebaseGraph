mod header;
use crate::api::lifecycle::mcp::formats::hermes::ManagedHermesEndpoint;
use crate::api::lifecycle::mcp::formats::model::ManagedStdioEntry;
use std::collections::BTreeMap;

pub(super) fn parse_hermes_endpoint_entries(
    existing: &str,
) -> Result<(BTreeMap<String, ManagedHermesEndpoint>, Option<String>), String> {
    validate_hermes_managed_markers(existing)?;
    let Some((start, end, start_marker, end_marker)) = find_marked_block(existing) else {
        return Ok((BTreeMap::new(), None));
    };
    let block = existing[start..end + end_marker.len()]
        .trim_end()
        .to_string();
    let entries = lines::parse(
        &block,
        (start_marker, end_marker),
        true,
        pending::Pending::endpoint,
    )?;
    Ok((entries, Some(block)))
}

pub(in crate::api::lifecycle) fn parse_hermes_managed_entries(
    existing: &str,
) -> Result<(BTreeMap<String, ManagedStdioEntry>, Option<String>), String> {
    validate_hermes_managed_markers(existing)?;
    let Some((start, end, start_marker, end_marker)) = find_marked_block(existing) else {
        return Ok((BTreeMap::new(), None));
    };
    if end < start {
        return Err("existing Hermes MCP block markers are out of order".to_string());
    }
    let after_end = end + end_marker.len();
    let block = existing[start..after_end].trim_end().to_string();
    let entries = lines::parse(&block, (start_marker, end_marker), false, |entry, name| {
        entry.stdio(name, "command")
    })?;
    Ok((entries, Some(block)))
}

mod lines;
mod markers;
mod pending;
use markers::*;
mod edit;
pub(super) use edit::*;

#[cfg(test)]
#[test]
fn reversed_markers_fail_validation() {
    assert!(markers::validate_hermes_managed_markers(
        "# codebaseGraph MCP servers end\n# codebaseGraph MCP servers start"
    )
    .is_err());
}

#[cfg(test)]
#[test]
fn args_marker_depends_on_entry_mode() {
    assert_eq!(header::name("  args:", true), Some("args"));
    assert_eq!(header::name("  args:", false), None);
    assert_eq!(header::name("    args:", true), None);
}
