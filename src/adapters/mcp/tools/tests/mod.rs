use super::error::map_error_to_transport;
use super::*;

#[test]
fn public_errors_map_to_mcp_failures_without_changing_codes() {
    let error = ApiError::new("graph_busy", "graph is busy")
        .with_details(json!({"operation": "query"}))
        .retryable(true);

    let payload = map_error_to_transport("graph_query", &error);

    assert_eq!(payload["error"]["tool"], "graph_query");
    assert_eq!(payload["error"]["code"], "graph_busy");
    assert_eq!(payload["error"]["message"], "graph is busy");
    assert_eq!(payload["error"]["details"]["operation"], "query");
    assert_eq!(payload["error"]["retryable"], true);
}

#[test]
fn mcp_specs_are_generated_from_registered_operation_metadata() {
    let specs = generate_mcp_specs().expect("MCP specs should generate");
    let tools = specs["tools"].as_array().expect("tools should be an array");
    let names = tools
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        vec![
            "graph_architecture_queries",
            "graph_change_impact",
            "graph_context",
            "graph_health",
            "graph_query",
            "graph_query_helpers",
            "graph_schema",
            "graph_search",
            "graph_syntax",
        ]
    );
    let search = tools
        .iter()
        .find(|tool| tool["name"] == "graph_search")
        .expect("search tool should be advertised");
    assert_eq!(
        search["inputSchema"]["properties"]["detail"]["enum"],
        json!(["standard", "slim"])
    );
    assert_eq!(
        search["inputSchema"]["properties"]["profile"]["default"],
        "brief"
    );
    assert_eq!(search["inputSchema"]["properties"]["limit"]["default"], 3);
    assert_eq!(
        search["inputSchema"]["properties"]["layer"],
        json!({"type":"string","enum":["semantic","syntax","hybrid"],"default":"semantic"})
    );
    assert_eq!(search["inputSchema"]["required"], json!(["query"]));
    let context = tools
        .iter()
        .find(|tool| tool["name"] == "graph_context")
        .expect("context tool should be advertised");
    assert_eq!(
        context["inputSchema"]["properties"]["layer"],
        json!({"type":"string","enum":["semantic","syntax","hybrid"],"default":"semantic"})
    );
    let syntax = tools
        .iter()
        .find(|tool| tool["name"] == "graph_syntax")
        .expect("syntax tool should be advertised");
    assert_eq!(syntax["inputSchema"]["required"], json!(["language"]));
    assert_eq!(
        syntax["inputSchema"]["properties"]["language"]["enum"],
        json!([
            "c",
            "cpp",
            "css",
            "fortran",
            "go",
            "html",
            "javascript",
            "markdown",
            "python",
            "rust",
            "tsx",
            "typescript",
            "webassembly"
        ])
    );
}
#[test]
fn typed_content_is_opt_in() {
    let payload = json!({"k":1});
    let result = output::success(payload.clone(), OutputFormat::Typed, false).unwrap();
    assert!(result.get("structuredContent").is_none());
    assert_eq!(result["content"][0]["text"], payload.to_string());
}

#[test]
fn change_impact_catalog_has_only_semantic_context_options() {
    let specs = generate_mcp_specs().unwrap();
    let item = specs["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["name"] == "graph_change_impact")
        .unwrap();
    let schema = &item["inputSchema"];
    assert_eq!(schema["additionalProperties"], false);
    let properties = &schema["properties"];
    for key in ["profile", "layer"] {
        assert!(properties.get(key).is_none());
    }
    for key in ["query", "node_id", "node_type", "max_depth"] {
        assert!(properties.get(key).is_some());
    }
}
