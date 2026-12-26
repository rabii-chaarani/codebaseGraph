use super::*;
pub(super) fn replace(existing: &str, managed: &BTreeMap<String, ManagedHermesEndpoint>) -> String {
    if managed.is_empty() {
        remove_marked_block(existing).0
    } else {
        upsert_marked_block(existing, &hermes_yaml_block_from_endpoint_entries(managed)).0
    }
}
pub(super) fn previous(entry: Option<ManagedHermesEndpoint>) -> serde_json::Value {
    entry
        .map(|entry| match entry {
            ManagedHermesEndpoint::Stdio(entry) => {
                json!({"command": entry.command, "args": entry.args})
            }
            ManagedHermesEndpoint::Http { url } => json!({"url": url}),
        })
        .unwrap_or(serde_json::Value::Null)
}
