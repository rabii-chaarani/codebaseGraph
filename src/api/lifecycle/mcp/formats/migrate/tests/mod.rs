use super::*;
fn descriptor() -> McpServerDescriptor {
    McpServerDescriptor {
        name: "codebase_graph_example".into(),
        command: "/bin/tool".into(),
        args: vec!["mcp".into(), "start".into()],
        repo_root: "/repo".into(),
        timeout: 60,
        setup_config_path: None,
        tool_policy: None,
    }
}
const URL: &str = "http://127.0.0.1:42001/mcp";
#[test]
fn migration_preserves_foreign_registrations_and_rejects_ambiguous_entries() {
    let d = descriptor();
    let mut payload = json!({"extra":42,"mcpServers":{"another":{"command":"foreign"},&d.name:{"type":"http","url":URL}}});
    let after = migrate("generic", &payload.to_string(), &d, URL)
        .unwrap()
        .unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&after).unwrap();
    assert_eq!(parsed["extra"], 42);
    assert_eq!(
        parsed["mcpServers"]["another"],
        payload["mcpServers"]["another"]
    );
    assert_eq!(parsed["mcpServers"][&d.name]["command"], d.command);
    assert!(migrate("generic", &after, &d, URL).unwrap().is_none());
    payload["mcpServers"][&d.name]["headers"] = json!({"Authorization":"custom"});
    assert!(migrate("generic", &payload.to_string(), &d, URL).is_err());
}
#[test]
fn migrate_only_managed_codex_and_hermes_blocks() {
    let d = descriptor();
    let toml = format!(
        "model = 'keep'\n[mcp_servers.{}]\nurl = \"{URL}\"\nstartup_timeout_sec = 60\n",
        d.name
    );
    let result = migrate("codex", &toml, &d, URL).unwrap().unwrap();
    assert!(result.starts_with("model = 'keep'"));
    assert!(result.contains("command = \"/bin/tool\""));
    assert!(migrate("codex", &(toml + "env = {}\n"), &d, URL).is_err());
    let mut entries = std::collections::BTreeMap::new();
    entries.insert(
        d.name.clone(),
        ManagedHermesEndpoint::Http { url: URL.into() },
    );
    let yaml = hermes_yaml_block_from_endpoint_entries(&entries);
    let result = migrate("hermes", &yaml, &d, URL).unwrap().unwrap();
    assert!(result.contains("type: stdio"));
}
