use super::*;

#[test]
fn mcp_options_resolve_config_defaults_and_cli_overrides() {
    let root = unique_temp_dir("codebase-graph-rust-mcp-runtime-settings");
    let state = root.join(".codebaseGraph");
    fs::create_dir_all(&state).unwrap();
    fs::write(
        state.join("config.json"),
        serde_json::to_vec(&json!({
            "schema_version": 3,
            "repo_root": root,
            "refresh": {"policy": "off", "backend": "auto", "reconcile_interval_ms": 1234},
            "materialization": {
                "spill_chunk_mib": 45,
                "max_parallelism": 3
            }
        }))
        .unwrap(),
    )
    .unwrap();

    let options = McpServeOptions::parse(
        &[
            "--repo-root".into(),
            root.to_string_lossy().into_owned(),
            "--refresh-policy".into(),
            "leader".into(),
            "--refresh-backend".into(),
            "poll".into(),
            "--spill-chunk-mib".into(),
            "64".into(),
            "--max-parallelism".into(),
            "4".into(),
        ],
        format::mcp_help(),
    )
    .unwrap();
    let settings = options.runtime_settings().unwrap();
    assert_eq!(
        settings.refresh_policy,
        crate::api::context::GraphRefreshPolicy::Leader
    );
    assert_eq!(
        settings.refresh_backend,
        crate::api::context::GraphRefreshBackend::Poll
    );
    assert_eq!(settings.reconcile_interval_ms, 1234);
    assert_eq!(settings.spill_chunk_mib, 64);
    assert_eq!(settings.max_parallelism, 4);

    let stdio = McpServeOptions::parse(
        &[
            "--repo-root".into(),
            root.to_string_lossy().into_owned(),
            "--refresh-policy".into(),
            "off".into(),
        ],
        format::mcp_help(),
    )
    .unwrap();
    assert_eq!(
        stdio.runtime_settings().unwrap().refresh_policy,
        crate::api::context::GraphRefreshPolicy::Off
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn mcp_options_reject_removed_memory_flags() {
    for option in ["--worker-memory-mib", "--rust-memory-mib"] {
        let error =
            McpServeOptions::parse(&[option.into(), "1".into()], format::mcp_help()).unwrap_err();
        assert!(error.contains("unknown mcp start option"));
    }
}

#[test]
fn mcp_graph_query_binds_json_parameters() {
    let root = unique_temp_dir("codebase-graph-rust-mcp-query-params");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("service.py"), "def helper():\n    return 1\n").unwrap();
    setup_fixture_repo(&root);

    let options = McpServeOptions {
        repo_root: Some(root.clone()),
        ..Default::default()
    };
    let result = mcp_call_tool_result(
        "graph_query",
        &json!({
            "statement": "MATCH (n) WHERE n.path = $path RETURN n.path LIMIT 1",
            "parameters": {"path": "service.py"},
            "output_format": "json",
            "include_structured_content": true,
        }),
        &options,
    )
    .unwrap();

    assert_eq!(result["isError"], false);
    assert_eq!(result["structuredContent"]["row_count"], 1);
    assert_eq!(result["structuredContent"]["rows"][0][0], "service.py");
    let text_payload: serde_json::Value =
        serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text_payload["rows"][0][0], "service.py");
    let _ = fs::remove_dir_all(root);
}

fn mcp_test_graph_busy(request: &serde_json::Value, response: &serde_json::Value) -> bool {
    request["method"] == "tools/call"
        && response["id"] == request["id"]
        && response["result"]["isError"] == true
        && response["result"]["structuredContent"]["error"]["tool"] == request["params"]["name"]
        && response["result"]["structuredContent"]["error"]["code"] == "graph_busy"
        && response["result"]["structuredContent"]["error"]["retryable"] == true
}

#[test]
fn mcp_test_busy_retry_requires_matching_typed_predispatch_error() {
    let request = json!({"id": 3, "method": "tools/call", "params": {"name": "graph_health"}});
    let busy = json!({"id": 3, "result": {"isError": true, "structuredContent": {"error": {
        "tool": "graph_health", "code": "graph_busy", "retryable": true
    }}}});
    assert!(mcp_test_graph_busy(&request, &busy));
    for (pointer, value) in [
        ("/id", json!(4)),
        ("/result/isError", json!(false)),
        (
            "/result/structuredContent/error/tool",
            json!("graph_search"),
        ),
        (
            "/result/structuredContent/error/code",
            json!("coordinator_transport_error"),
        ),
        ("/result/structuredContent/error/retryable", json!(false)),
        ("/result/structuredContent/error/retryable", json!(null)),
        ("/result/structuredContent/error/retryable", json!("true")),
    ] {
        let mut other = busy.clone();
        *other.pointer_mut(pointer).unwrap() = value;
        assert!(
            !mcp_test_graph_busy(&request, &other),
            "unexpected retry: {other}"
        );
    }
    assert!(!mcp_test_graph_busy(
        &json!({"method": "initialize", "id": 3}),
        &busy
    ));
}

#[test]
fn mcp_stdio_serves_tools_and_tool_errors() {
    let root = unique_temp_dir("codebase-graph-rust-mcp");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("service.py"),
        "class SampleService:\n    def helper(self):\n        return 1\n",
    )
    .unwrap();
    setup_search_fixture_repo(&root);

    let [initialize, initialized] = handshake();
    let requests = [
        initialize,
        initialized,
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list",
            "params": {},
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "graph_health",
                "arguments": {"include_structured_content": true},
            },
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {
                "name": "graph_search",
                "arguments": {
                    "query": "SampleService",
                    "limit": 2,
                    "output_format": "json",
                    "include_structured_content": true,
                },
            },
        }),
        json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {
                "name": "graph_query",
                "arguments": {
                    "statement": "MATCH (n) DELETE n",
                    "include_structured_content": true,
                },
            },
        }),
        json!({"jsonrpc":"2.0","id": "工具","method":"tools/call","params":{"name":"unknown","arguments":{}}}),
        json!({"jsonrpc":"2.0","id":7,"method":"ping"}),
    ];
    let options = McpServeOptions {
        repo_root: Some(root.clone()),
        ..Default::default()
    };
    let responses = exchange(&options, &requests, mcp_test_graph_busy);

    assert_eq!(responses.len(), 7);
    assert_eq!(responses[5]["error"]["code"], -32602);
    assert_eq!(responses[6]["result"], json!({}));
    assert_eq!(responses[0]["result"]["protocolVersion"], "2025-11-25");
    let tools = responses[1]["result"]["tools"].as_array().unwrap();
    let mut catalog = tools.clone();
    catalog.sort_by_key(|tool| tool["name"].as_str().unwrap().to_owned());
    let expected: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../../../../tests/support/rmcp/tools.json")).unwrap();
    assert_eq!(catalog, expected);
    assert!(tools.iter().any(|tool| tool["name"] == "graph_health"));
    assert!(tools.iter().any(|tool| tool["name"] == "graph_search"));
    assert!(tools.iter().any(|tool| tool["name"] == "graph_query"));
    for tool in tools {
        let properties = &tool["inputSchema"]["properties"];
        assert!(properties.get("worker_memory_mib").is_none());
        assert!(properties.get("rust_memory_mib").is_none());
    }
    assert!(tools.iter().all(|tool| tool["inputSchema"]["properties"]
        .get("output_format")
        .is_some()));
    assert!(tools.iter().all(|tool| tool["inputSchema"]["properties"]
        .get("include_structured_content")
        .is_some()));

    assert_eq!(
        responses[2]["result"]["isError"],
        false,
        "unexpected graph_health MCP response: {}",
        serde_json::to_string_pretty(&responses[2]).unwrap()
    );
    assert_eq!(responses[2]["result"]["structuredContent"]["ok"], true);
    assert_eq!(
        responses[2]["result"]["structuredContent"]["refresh"]["enabled"],
        true
    );
    assert!(responses[2]["result"]["structuredContent"]["refresh"]["backend"].is_string());
    assert!(responses[2]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .starts_with("health ok=true"));

    let search_text = responses[3]["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    let search_payload: serde_json::Value = serde_json::from_str(search_text).unwrap();
    assert!(search_payload["results"]
        .as_array()
        .unwrap()
        .iter()
        .any(|hit| hit["label"] == "SampleService"));

    assert_eq!(responses[4]["result"]["isError"], true);
    assert_eq!(
        responses[4]["result"]["structuredContent"]["error"]["tool"],
        "graph_query"
    );
    assert!(responses[4]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .starts_with("error tool=graph_query type=ValueError"));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn mcp_stdio_refresh_policy_off_is_watcher_free() {
    let root = unique_temp_dir("codebase-graph-rust-mcp-refresh-off");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("service.py"), "def helper():\n    return 1\n").unwrap();
    setup_fixture_repo(&root);

    let [initialize, initialized] = handshake();
    let input = [
        initialize,
        initialized,
        json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": "graph_health",
                "arguments": {"include_structured_content": true},
            },
        }),
    ];
    let options = McpServeOptions {
        repo_root: Some(root.clone()),
        refresh_policy: Some(crate::api::context::GraphRefreshPolicy::Off),
        ..Default::default()
    };
    let responses = exchange(&options, &input, mcp_test_graph_busy);
    assert!(responses[1]["result"]["structuredContent"]["refresh"].is_null());
    let _ = fs::remove_dir_all(root);
}

fn handshake() -> [serde_json::Value; 2] {
    [
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {"protocolVersion": "2025-11-25", "clientInfo":{"name":"test","version":"1"},"capabilities":{}},
        }),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    ]
}

#[test]
fn change_impact_stdio_matches_profile_and_recovers_from_invalid_input() {
    let root = unique_temp_dir("impact-stdio");
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("service.py"),
        concat!(
            "def helper():\n    return 1\n",
            "def invoice():\n    return helper()\n",
            "def entry():\n    return invoice()\n",
            "def unrelated():\n    pass\n"
        ),
    )
    .unwrap();
    setup_search_fixture_repo(&root);
    let options = McpServeOptions {
        repo_root: Some(root.clone()),
        ..Default::default()
    };
    let call = |id: u32, name: &str, mut args: serde_json::Value| {
        args["include_structured_content"] = json!(true);
        json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":args}})
    };
    let [init, ready] = handshake();
    let tool = "graph_change_impact";
    let mut query = json!({"query":"invoice","output_format":"json","context_limit":12});
    let search = call(2, tool, query.clone());
    query["profile"] = json!("change_impact");
    query["layer"] = json!("semantic");
    let results = exchange(
        &options,
        &[
            init,
            ready,
            search,
            call(3, "graph_context", query),
            call(4, tool, json!({"query":"invoice","profile":"brief"})),
            json!({"jsonrpc":"2.0","id":5,"method":"ping"}),
        ],
        mcp_test_graph_busy,
    );
    let payload = &results[1]["result"]["structuredContent"];
    assert_eq!(payload["profile"], "change_impact", "{results:?}");
    assert_eq!(payload, &results[2]["result"]["structuredContent"]);
    assert_eq!(results[3]["result"]["isError"], true);
    assert_eq!(
        results[3]["result"]["structuredContent"]["error"]["tool"],
        tool
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(
            results[1]["result"]["content"][0]["text"].as_str().unwrap()
        )
        .unwrap(),
        *payload
    );
    assert_eq!(results[4]["result"], json!({}));
    let target = payload["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|hit| hit["label"] == "invoice" && hit["type"] == "Function")
        .unwrap();
    let [init, ready] = handshake();
    let mut node =
        json!({"node_id":target["id"],"node_type":"Function","max_depth":1,"context_limit":20});
    let explicit = call(2, tool, node.clone());
    node["profile"] = json!("change_impact");
    let results = exchange(
        &options,
        &[
            init,
            ready,
            explicit,
            call(3, "graph_context", node),
            call(4, tool, json!({"query":"missingxyzabc"})),
            call(
                5,
                tool,
                json!({"node_id":target["id"],"node_type":"Function","context_limit":1}),
            ),
            call(
                6,
                tool,
                json!({"node_id":target["id"],"node_type":"Function","max_depth":0}),
            ),
        ],
        mcp_test_graph_busy,
    );
    assert_eq!(results[1]["result"], results[2]["result"]);
    let rows = results[1]["result"]["structuredContent"]["context"]
        .as_array()
        .unwrap();
    assert!(
        rows.iter()
            .any(|r| r["direction"] == "incoming" && r["relation"] == "Defines"),
        "{rows:?}"
    );
    assert!(rows.iter().all(|r| r["label"] != "unrelated"));
    assert_eq!(
        results[4]["result"]["structuredContent"]["context"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        results[5]["result"]["structuredContent"]["context"],
        json!([])
    );
    assert_eq!(
        results[3]["result"]["structuredContent"]["results"],
        json!([])
    );
    fs::remove_dir_all(root).unwrap();
}
