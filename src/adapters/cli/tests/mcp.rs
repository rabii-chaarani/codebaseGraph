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
    for option in [
        "--worker-memory-mib",
        "--rust-memory-mib",
        "--db",
        "--manifest",
    ] {
        let error =
            McpServeOptions::parse(&[option.into(), "1".into()], format::mcp_help()).unwrap_err();
        assert!(error.contains("unknown mcp start option"));
    }
}

#[test]
fn mcp_graph_query_rejects_json_parameters() {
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

    assert_eq!(result["isError"], true);
    let error = &result["structuredContent"]["error"];
    assert_eq!(error["code"], "invalid_syntax_request");
    let text_payload: serde_json::Value =
        serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text_payload["error"], *error);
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
    setup_fixture_repo(&root);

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
    assert_eq!(
        responses[2]["result"]["structuredContent"]["graph_readable"],
        true
    );
    assert_eq!(
        responses[2]["result"]["structuredContent"]["refresh"]["enabled"],
        true
    );
    assert!(responses[2]["result"]["structuredContent"]["refresh"]["backend"].is_string());
    assert!(responses[2]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .starts_with("health\n"));

    let search_text = responses[3]["result"]["content"][0]["text"]
        .as_str()
        .unwrap();
    let search_payload: serde_json::Value = serde_json::from_str(search_text).unwrap();
    assert!(search_payload["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|hit| hit["preview"] == "SampleService"));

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
fn stdio_rejects_retired_tools_and_recovers_from_invalid_input() {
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
    setup_fixture_repo(&root);
    let options = McpServeOptions {
        repo_root: Some(root.clone()),
        ..Default::default()
    };
    let call = |id: u32, name: &str, mut args: serde_json::Value| {
        args["include_structured_content"] = json!(true);
        json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":args}})
    };
    let [init, ready] = handshake();
    let results = exchange(
        &options,
        &[
            init,
            ready,
            call(2, "graph_change_impact", json!({"query":"invoice"})),
            call(
                3,
                "graph_context",
                json!({"query":"invoice","profile":"change_impact","layer":"semantic"}),
            ),
            call(4, "graph_architecture_queries", json!({"group":"overview"})),
            json!({"jsonrpc":"2.0","id":5,"method":"ping"}),
            call(
                6,
                "graph_search",
                json!({"label":"invoice","output_format":"json"}),
            ),
        ],
        mcp_test_graph_busy,
    );
    assert_eq!(results[1]["error"]["code"], -32602);
    assert_eq!(results[2]["result"]["isError"], true);
    assert_eq!(
        results[2]["result"]["structuredContent"]["error"]["tool"],
        "graph_context"
    );
    assert_eq!(results[3]["error"]["code"], -32602);
    assert_eq!(results[4]["result"], json!({}));
    let payload = &results[5]["result"]["structuredContent"];
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(
            results[5]["result"]["content"][0]["text"].as_str().unwrap()
        )
        .unwrap(),
        *payload
    );
    let id = &payload["nodes"][0]["id"];
    let [init, ready] = handshake();
    let results = exchange(
        &options,
        &[
            init,
            ready,
            call(2, "graph_change_impact", json!({"node_id":id})),
            call(
                3,
                "graph_context",
                json!({"node_id":id,"relation":"ancestors","limit":1}),
            ),
            call(4, "graph_search", json!({"query":"missingxyzabc"})),
            call(
                5,
                "graph_context",
                json!({"node_id":id,"node_type":"Function","max_depth":0}),
            ),
            call(
                6,
                "graph_context",
                json!({"node_id":id,"relation":"parent"}),
            ),
        ],
        mcp_test_graph_busy,
    );
    assert_eq!(results[1]["error"]["code"], -32602);
    let context = &results[2]["result"]["structuredContent"];
    assert_eq!(context["nodes"].as_array().unwrap().len(), 1);
    assert_eq!(context["nodes"][0]["kind"], "function_definition");
    assert_eq!(context["truncated"], true);
    assert_eq!(
        results[3]["result"]["structuredContent"]["nodes"],
        json!([])
    );
    assert_eq!(results[4]["result"]["isError"], true);
    assert_eq!(
        results[5]["result"]["structuredContent"]["nodes"],
        context["nodes"]
    );
    fs::remove_dir_all(root).unwrap();
}
