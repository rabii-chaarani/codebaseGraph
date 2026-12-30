use codebase_graph::api::*;
#[test]
fn syntax_contract() {
    std::env::set_var("CODEBASE_GRAPH_AST_V6", "1");
    let api = CodebaseGraphApi::new();
    let tools: Vec<_> = api
        .operation_descriptors()
        .into_iter()
        .filter_map(|d| d.mcp_tool_name)
        .collect();
    assert_eq!(
        tools,
        [
            "graph_context",
            "graph_health",
            "graph_query",
            "graph_query_helpers",
            "graph_schema",
            "graph_search",
            "graph_syntax"
        ]
    );
    use std::time::{SystemTime, UNIX_EPOCH};
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("syntax-api-{nonce}"));
    fs::create_dir(&dir).unwrap();
    let root = dir.canonicalize().unwrap();
    let query = json!({"language":"rust","query":"(function_item name: (identifier) @name)"});
    assert_eq!(
        call(&root, "health", json!({})).unwrap()["pending_migration"],
        true
    );
    assert_eq!(
        call(&root, "query", query.clone()).unwrap_err().code,
        "migration_required"
    );
    assert!(!root.join(".codebaseGraph").exists());
    rejected_overrides(&root);
    seed(&root, "fn sample() {}");
    parity(&root, query.clone());
    errors(&root);
    fs::write(root.join("file.rs"), "fn changed() {}").unwrap();
    let stale = call(&root, "query", query).unwrap();
    assert_eq!(stale["complete"], false);
    assert_eq!(stale["matches"], json!([]));
    assert_eq!(stale["issues"]["file.rs"], "changed");
    assert_eq!(
        call(&root, "health", json!({})).unwrap()["freshness"],
        "stale_or_unavailable"
    );
    fs::remove_dir_all(root).unwrap();
}
use serde_json::{json, Value};
use std::{
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Command, Stdio},
};
fn call(root: &Path, id: &str, arguments: Value) -> Result<Value, ApiError> {
    let repo = RepoSelector {
        repo_root: Some(root.into()),
        ..Default::default()
    };
    CodebaseGraphApi::new()
        .execute_invocation(
            id,
            &OperationInvocation {
                repo,
                arguments,
                output_format: OutputFormat::Typed,
            },
        )
        .map(|r| r.payload)
}
fn seed(root: &Path, source: &str) {
    let store = root.join(".codebaseGraph/syntax-v6");
    fs::create_dir_all(&store).unwrap();

    fs::write(root.join("file.rs"), source).unwrap();
    let input = SyntaxInput {
        path: "file.rs".into(),
        source: source.into(),
        fingerprint: syntax_fingerprint("rust").unwrap(),
        profile: codebase_graph::protocol::LanguageProfile {
            language: "rust".into(),
            grammar_package: "tree_sitter_rust".into(),
            grammar_version: "tree_sitter_rust@0.24.2".into(),
            suffixes: vec![],
            capture_mappings: vec![],
            root_node_types: vec![],
        },
    };
    refresh_syntax(&store, || Ok(vec![input])).unwrap();
}
fn cli(root: &Path, args: &[&str]) -> Result<Value, String> {
    let mut bytes = vec![];
    codebase_graph::cli::run(
        args.iter()
            .copied()
            .chain(["--json", "--repo-root", root.to_str().unwrap()]),
        &mut bytes,
    )?;
    Ok(serde_json::from_slice(&bytes).unwrap())
}
fn parity(root: &Path, query: Value) {
    assert_eq!(
        cli(root, &["codebase-search", "--label=--brand"]).unwrap(),
        call(root, "search", json!({"label":"--brand"})).unwrap()
    );
    let found = call(root, "search", json!({"query":"sample"})).unwrap();
    assert_eq!(found, cli(root, &["codebase-search", "sample"]).unwrap());
    let id = &found["nodes"][0]["id"];
    let context = call(root, "context", json!({"node_id":id,"relation":"parent"})).unwrap();
    assert_eq!(context["nodes"][0]["kind"], "function_item");
    assert_eq!(
        context,
        cli(
            root,
            &[
                "codebase-context",
                "--node-id",
                &id.to_string(),
                "--relation",
                "parent"
            ]
        )
        .unwrap()
    );
    let result = call(root, "query", query.clone()).unwrap();
    assert_eq!(&result["matches"][0]["captures"][0]["id"], id);
    assert_eq!(
        result,
        cli(
            root,
            &[
                "graph-query",
                "--language",
                "rust",
                "--query",
                query["query"].as_str().unwrap()
            ]
        )
        .unwrap()
    );
    mcp(root, query, &result);
}
fn errors(root: &Path) {
    for (id, args) in [
        ("query", json!({"statement":"MATCH (n) RETURN n"})),
        (
            "query",
            json!({"language":"rust","query":"MATCH (n) RETURN n"}),
        ),
        ("search", json!({"query":"sample","layer":"semantic"})),
        ("syntax", json!({"language":"markdown"})),
        (
            "context",
            json!({"path":"file.rs","byte":0,"profile":"brief"}),
        ),
        ("architecture-queries", json!({})),
        ("change_impact", json!({})),
    ] {
        assert!(call(root, id, args).is_err(), "{id}");
    }
    assert!(cli(root, &["codebase-search", "sample", "--layer", "syntax"]).is_err());
}
fn mcp(root: &Path, mut args: Value, expected: &Value) {
    let mut child = server(root).spawn().unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut send = |id: u8, method: &str, params: Value| {
        let mut msg = json!({"jsonrpc":"2.0","method":method,"params":params});
        if id != 0 {
            msg["id"] = json!(id);
        }
        writeln!(input, "{msg}").unwrap();
        if id == 0 {
            return Value::Null;
        }
        let reply: Value = serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
        assert_eq!(reply["id"], id, "{reply}");
        reply["result"].clone()
    };
    send(
        1,
        "initialize",
        json!({"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"syntax","version":"1"}}),
    );
    send(0, "notifications/initialized", json!({}));
    reject_legacy_follower(root);
    let list = send(2, "tools/list", json!({}));
    assert_eq!(list["tools"].as_array().unwrap().len(), 7);
    args["include_structured_content"] = json!(true);
    let result = send(
        3,
        "tools/call",
        json!({"name":"graph_query","arguments":args}),
    );
    assert_eq!(&result["structuredContent"], expected, "{result}");
    let error = send(
        4,
        "tools/call",
        json!({"name":"graph_query","arguments":{"statement":"RETURN 1"}}),
    );
    assert_eq!(error["isError"], true);
    let large = oversized(root);
    let failure = send(
        5,
        "tools/call",
        json!({"name":"graph_query","arguments":large}),
    );
    assert_eq!(
        failure["structuredContent"]["error"]["code"], "response_too_large",
        "{failure}"
    );
    let next = send(
        6,
        "tools/call",
        json!({"name":"graph_search","arguments":{"query":"sample"}}),
    );
    assert_eq!(next["isError"], false);
    drop(input);
    assert!(child.wait().unwrap().success());
}

fn server(root: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_codebase-graph"));
    command
        .args(["mcp", "start", "--refresh-policy", "off", "--repo-root"])
        .arg(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    command
}
fn reject_legacy_follower(root: &Path) {
    let state = fs::read_dir(root.join(".codebaseGraph"))
        .unwrap()
        .flatten()
        .map(|f| f.path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with(".direct-coordinator-")
                && p.extension().is_some_and(|e| e == "json")
        })
        .unwrap();
    let before = fs::read(&state).unwrap();
    let mut other = server(root)
        .env_remove("CODEBASE_GRAPH_AST_V6")
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let request = json!({"jsonrpc":"2.0","method":"initialize","id":1,"params":{"clientInfo":{"name":"legacy","version":"5"},"capabilities":{},"protocolVersion":"2025-11-25"}});
    writeln!(other.stdin.take().unwrap(), "{request}").unwrap();
    let output = other.wait_with_output().unwrap();
    assert!(!output.status.success() && output.stdout.is_empty());
    assert_eq!(fs::read(state).unwrap(), before);
}
fn rejected_overrides(root: &Path) {
    let api = CodebaseGraphApi::new();
    let repo = RepoSelector {
        repo_root: Some(root.into()),
        db_path: Some(root.join("old.ldb")),
        ..Default::default()
    };
    let health = OperationRequest::Health(HealthRequest {
        repo: repo.clone(),
        confirm_legacy_quiescence: true,
        refresh_status: None,
        output_format: OutputFormat::Typed,
    });
    assert_eq!(
        api.execute_operation(&health).unwrap_err().code,
        "unsupported_operation"
    );
    assert!(!root.join(".codebaseGraph").exists());
    let inv = OperationInvocation {
        repo,
        arguments: json!({}),
        output_format: OutputFormat::Typed,
    };
    assert_eq!(
        api.execute_invocation("schema", &inv).unwrap_err().code,
        "invalid_syntax_request"
    );
}

fn oversized(root: &Path) -> Value {
    seed(root, &"fn sample() {}\n".repeat(1400));
    let pattern = format!("(source_file (function_item)+ @{})", "a".repeat(3200));
    let args = json!({"language":"rust","query":pattern,"include_structured_content":true});
    let error = call(root, "query", args.clone()).unwrap_err();
    assert_eq!(error.code, "response_too_large");
    assert_eq!(
        cli(
            root,
            &["graph-query", "--language", "rust", "--query", &pattern]
        )
        .unwrap_err(),
        error.message
    );
    args
}
