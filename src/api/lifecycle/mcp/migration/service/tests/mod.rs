use super::*;
#[test]
fn legacy_service_requires_exact_generated_manifest() {
    let root = Path::new("/tmp/graph repo");
    let legacy = identity::Legacy {
        fingerprint: "0123456789abcdef".into(),
        state_dir: root.join(".state"),
        id: "io.codebasegraph.mcp.0123456789abcdef".into(),
        port: 42000,
        url: "http://127.0.0.1:42000/mcp".into(),
    };
    let spec = manifest::Spec::new(root, &legacy);
    let text = spec
        .template()
        .replace("__LEGACY_BINARY__", "codebase-graph");
    assert!(spec.matches(&text));
    assert!(!spec.matches(&(text.clone() + "ExecStartPost=other\n")));
    assert!(!spec.matches(&text.replace("42000", "42001")));
    assert!(!spec.matches(&text.replace("graph repo", "another repo")));
}
