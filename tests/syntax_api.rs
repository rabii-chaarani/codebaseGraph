use codebase_graph::api::*;
#[test]
fn syntax_contract() {
    let api = CodebaseGraphApi::new();
    let tools: Vec<_> = api
        .operation_descriptors()
        .into_iter()
        .filter_map(|d| d.mcp_tool_name)
        .collect();
    assert_eq!(
        tools,
        [
            "graph_calls",
            "graph_context",
            "graph_health",
            "graph_impact",
            "graph_query",
            "graph_query_helpers",
            "graph_references",
            "graph_resolve",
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
    assert_eq!(list["tools"].as_array().unwrap().len(), 11);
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
    semantic_parity(root, &mut send);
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
    let mut legacy: Value = serde_json::from_slice(&before).unwrap();
    assert_eq!(legacy["version"], 2);
    legacy["version"] = json!(1);
    let old = serde_json::to_vec(&legacy).unwrap();
    fs::write(&state, &old).unwrap();
    let mut other = server(root).stderr(Stdio::piped()).spawn().unwrap();
    let request = json!({"jsonrpc":"2.0","method":"initialize","id":1,"params":{"clientInfo":{"name":"legacy","version":"5"},"capabilities":{},"protocolVersion":"2025-11-25"}});
    writeln!(other.stdin.take().unwrap(), "{request}").unwrap();
    let output = other.wait_with_output().unwrap();
    assert!(!output.status.success() && output.stdout.is_empty());
    assert_eq!(fs::read(&state).unwrap(), old);
    fs::write(state, before).unwrap();
}
fn rejected_overrides(root: &Path) {
    let api = CodebaseGraphApi::new();
    let repo = RepoSelector {
        repo_root: Some(root.into()),
        db_path: Some(root.join("old.ldb")),
        ..Default::default()
    };
    assert!(serde_json::from_value::<OperationRequest>(json!({"operation":"Health","request":{"repo":repo,"confirm_legacy_quiescence":true,"output_format":"Typed"}})).is_err());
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

fn semantic_parity(root: &Path, send: &mut impl FnMut(u8, &str, Value) -> Value) {
    let source = "def run(): pass\nrun()";
    let input = SyntaxInput {
        source: source.into(),
        path: "app.py".into(),
        fingerprint: syntax_fingerprint("python").unwrap(),
        profile: codebase_graph::protocol::LanguageProfile {
            language: "python".into(),
            grammar_package: "tree_sitter_python".into(),
            grammar_version: "tree_sitter_python@0.25.0".into(),
            suffixes: vec![],
            root_node_types: vec![],
        },
    };
    refresh_syntax(&root.join(".codebaseGraph/syntax-v6"), || Ok(vec![input])).unwrap();
    let args = json!({"path":"app.py","byte":source.rfind("run").unwrap()});
    let expected = call(root, "resolve", args.clone()).unwrap();
    assert_eq!(
        expected["generation"],
        call(root, "health", json!({})).unwrap()["generation"]
    );
    assert!(expected["generation"].is_string());
    assert_eq!(expected["definition"]["bytes"]["start"], 4);
    let hit = call(root, "context", args.clone()).unwrap();
    let id = &hit["nodes"][0]["id"];
    assert_eq!(
        call(root, "resolve", json!({"node_id":id})).unwrap(),
        expected
    );
    let result = send(
        7,
        "tools/call",
        json!({"name":"graph_resolve","arguments":{"node_id":id,"include_structured_content":true}}),
    );
    assert_eq!(result["structuredContent"], expected, "{result}");
    let arg =
        json!({"path":"app.py","byte":4,"direction":"outgoing","include_structured_content":true});
    let out = call(root, "calls", arg.clone()).unwrap();
    assert_eq!(out["edges"], json!([]));
    let reply = send(
        9,
        "tools/call",
        json!({"name":"graph_calls","arguments":arg}),
    );
    assert_eq!(reply["structuredContent"], out);
    for (op, extra) in [
        ("references", json!({})),
        ("impact", json!({})),
        ("calls", json!({"direction":"incoming"})),
    ] {
        let mut arg =
            json!({"path":"app.py","byte":4,"scope":"app.py","include_structured_content":true});
        arg.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let out = call(root, op, arg.clone()).unwrap();
        let reply = send(
            10,
            "tools/call",
            json!({"name":format!("graph_{op}"),"arguments":arg}),
        );
        assert_eq!(reply["structuredContent"], out);
    }
    for bad in [
        json!({}),
        json!({"node_id":id,"byte":0}),
        json!({"path":"app.py","byte":-1}),
        json!({"node_id":id,"relation":"parent"}),
        json!({"node_id":{"path":"app.py"}}),
        json!({"path":"app.py","byte":u64::MAX}),
    ] {
        assert!(call(root, "resolve", bad.clone()).is_err());
        let err = send(
            8,
            "tools/call",
            json!({"name":"graph_resolve","arguments":bad}),
        );
        assert_eq!(err["isError"], true, "{err}");
    }
}

fn python_input(path: &str, source: &str) -> SyntaxInput {
    SyntaxInput {
        source: source.into(),
        path: path.into(),
        fingerprint: syntax_fingerprint("python").unwrap(),
        profile: codebase_graph::protocol::LanguageProfile {
            language: "python".into(),
            grammar_package: "tree_sitter_python".into(),
            grammar_version: "tree_sitter_python@0.25.0".into(),
            suffixes: vec![],
            root_node_types: vec![],
        },
    }
}
fn with_files(case: &str, files: Vec<SyntaxInput>, check: impl FnOnce(&Path)) {
    let root = std::env::temp_dir().join(format!("sem-{case}-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let store = root.join(".codebaseGraph/syntax-v6");
    fs::create_dir_all(&store).unwrap();
    refresh_syntax(&store, || Ok(files)).unwrap();
    check(&root);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn outgoing_calls() {
    let source="from lib import go as start\ndef run():\n    start()\n    start()\n    def nested():\n        missing()\n";
    let lib = "def go():\n    go()\n";
    with_files(
        "calls",
        vec![python_input("app.py", source), python_input("lib.py", lib)],
        |root| {
            let mut args = json!({"path":"app.py","byte":source.find("run").unwrap(),"depth":5});
            let r = call(root, "calls", args.clone()).unwrap();
            assert_eq!(r["files_examined"], 2);
            assert_eq!(r["complete"], true, "{r}");
            assert_eq!(r["edges"].as_array().unwrap().len(), 3);
            assert_eq!(r["edges"][2]["depth"], 2);
            assert_eq!(r["edges"][0]["callee"]["id"]["path"], "lib.py");
            args["depth"] = json!(1);
            assert_eq!(
                call(root, "calls", args.clone()).unwrap()["edges"]
                    .as_array()
                    .unwrap()
                    .len(),
                2
            );
            for (k, v) in [("limit", 1), ("max_files", 1)] {
                let mut small = args.clone();
                small[k] = json!(v);
                let r = call(root, "calls", small).unwrap();
                assert_eq!(r["complete"], false);
                assert!(!r["issues"].as_array().unwrap().is_empty());
                assert_eq!(
                    r["issues"][0]["reason"],
                    if k == "limit" { "limit" } else { "budget" }
                );
            }
            for (k, v) in [("depth", 6), ("limit", 0), ("max_files", 51)] {
                let mut bad = args.clone();
                bad[k] = json!(v);
                assert!(call(root, "calls", bad).is_err());
            }
        },
    );
}
#[test]
fn dynamic_calls_are_partial() {
    let source = "def f():\n    def g(x=init()): pass\n    obj.method()\n    unknown()";
    with_files("dynamic", vec![python_input("app.py", source)], |root| {
        let r = call(root, "calls", json!({"path":"app.py","byte":0})).unwrap();
        assert_eq!(r["complete"], false);
        assert_eq!(r["edges"], json!([]));
        assert!(r["issues"].as_array().unwrap().len() >= 2);
    });
}

fn reverse_files() -> Vec<SyntaxInput> {
    let app="from lib import validate as check\ndef run():\n    check()\n    return check\ndef hidden(check):\n    check()\ndef main():\n    run()";
    vec![
        python_input("lib.py", "def validate(): pass"),
        python_input("src/a.py", app),
        python_input("src2/a.py", app),
    ]
}
#[test]
fn scoped_references() {
    with_files("refs", reverse_files(), |root| {
        let args = json!({"path":"lib.py","byte":4,"scope":"src"});
        let result = call(root, "references", args.clone()).unwrap();
        assert_eq!(result["complete"], true, "{result}");
        assert_eq!(result["files_examined"], 2);
        let refs = result["references"].as_array().unwrap();
        assert_eq!(refs.len(), 2);
        assert!(refs.iter().all(|item| item["site"]["path"] == "src/a.py"));
        let mut tiny = args.clone();
        tiny["max_files"] = json!(1);
        let partial = call(root, "references", tiny).unwrap();
        assert_eq!(partial["complete"], false);
        assert_eq!(partial["files_examined"], 1);
        for scope in [
            "",
            "/tmp",
            "src/../lib",
            "src/./a",
            "C:/src",
            "src\\x",
            "src//a",
        ] {
            let mut bad = args.clone();
            bad["scope"] = json!(scope);
            assert!(call(root, "references", bad).is_err());
        }
        assert!(call(root, "references", json!({"path":"lib.py","byte":4})).is_err());
        assert!(call(root, "calls", args).is_err());
    });
}
#[test]
fn incoming_edges() {
    with_files("incoming", reverse_files(), |root| {
        let mut args = json!({"path":"lib.py","byte":4,"direction":"incoming","depth":2});
        assert!(call(root, "calls", args.clone()).is_err());
        args["scope"] = json!("src/a.py");
        let r = call(root, "calls", args).unwrap();
        assert_eq!(r["complete"], true, "{r}");
        assert_eq!(r["edges"].as_array().unwrap().len(), 2);
        assert_eq!(r["edges"][0]["caller"]["preview"], "run");
        assert_eq!(r["edges"][1]["caller"]["preview"], "main");
        assert_eq!(r["edges"][1]["depth"], 2);
    });
}

#[test]
fn indirect_call_binding_cannot_prove_incoming_edge() {
    with_files(
        "indirect",
        vec![python_input(
            "app.py",
            "alias = dynamic\ndef run():\n    alias()",
        )],
        |root| {
            let result = call(
                root,
                "calls",
                json!({"path":"app.py","byte":0,"scope":".","direction":"incoming"}),
            )
            .unwrap();
            assert_eq!(result["edges"], json!([]));
            assert_eq!(result["complete"], false);
        },
    );
}

#[test]
fn discovery_ignores_other_languages_before_charging_files() {
    let rust = SyntaxInput {
        path: "a.rs".into(),
        source: "fn f() {}".into(),
        fingerprint: syntax_fingerprint("rust").unwrap(),
        profile: codebase_graph::protocol::LanguageProfile {
            language: "rust".into(),
            grammar_package: "tree_sitter_rust".into(),
            grammar_version: "tree_sitter_rust@0.24.2".into(),
            suffixes: vec![],
            root_node_types: vec![],
        },
    };
    with_files(
        "mixed",
        vec![
            rust,
            python_input("lib.py", "def validate(): pass"),
            python_input("client.py", "from lib import validate\nvalidate()"),
        ],
        |root| {
            let result = call(
                root,
                "references",
                json!({"path":"lib.py","byte":4,"scope":".","max_files":2}),
            )
            .unwrap();
            assert_eq!(result["complete"], true, "{result}");
            assert_eq!(result["references"].as_array().unwrap().len(), 1);
            assert_eq!(result["files_examined"], 2);
        },
    );
}

#[test]
fn coverage_failures_stop_before_another_decode() {
    let files = vec![
        python_input("lib.py", "def run(): pass"),
        python_input("a.py", "from m import *"),
        python_input("b.py", "from n import *"),
    ];
    with_files("coverage", files, |root| {
        let result = call(
            root,
            "references",
            json!({"path":"lib.py","byte":4,"scope":".","limit":1}),
        )
        .unwrap();
        assert_eq!(result["complete"], false);
        assert_eq!(result["issues"].as_array().unwrap().len(), 1);
        assert_eq!(result["files_examined"], 2);
    });
}

#[test]
fn impact_deduplicates_shortest_paths_and_excludes_origin() {
    let code = "def a(): c()\ndef b(): a(); a()\ndef c(): b()\ndef hidden(a): a()";
    with_files("impact", vec![python_input("cycle.py", code)], |root| {
        let mut args = json!({"path":"cycle.py","byte":0,"scope":"."});
        let r = call(root, "impact", args.clone()).unwrap();
        assert_eq!(r["affected"].as_array().unwrap().len(), 1);
        args["depth"] = json!(5);
        let r = call(root, "impact", args.clone()).unwrap();
        assert_eq!(r["complete"], true, "{r}");
        assert_eq!(r["edges"].as_array().unwrap().len(), 4);
        assert_eq!(r["affected"].as_array().unwrap().len(), 2);
        assert_eq!(r["affected"][0]["definition"]["preview"], "b");
        assert_eq!(r["affected"][1]["definition"]["preview"], "c");
        assert_eq!(r["affected"][1]["distance"], 2);
        assert_eq!(r["files_examined"], 1);
        args["limit"] = json!(1);
        let r = call(root, "impact", args.clone()).unwrap();
        assert_eq!(r["complete"], false);
        assert_eq!(r["truncated"], true);
        args["direction"] = json!("incoming");
        assert!(call(root, "impact", args).is_err());
        assert!(call(root, "impact", json!({"path":"cycle.py","byte":0})).is_err());
    });
}

#[path = "support/semantic/typescript.rs"]
mod typescript;

#[path = "support/semantic/rust.rs"]
mod rust;

#[path = "support/semantic/qualification.rs"]
mod qualification;

#[path = "support/semantic/languages.rs"]
mod languages;
