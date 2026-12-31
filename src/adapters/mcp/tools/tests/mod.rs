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
            "graph_syntax",
        ]
    );
    let search = tools
        .iter()
        .find(|tool| tool["name"] == "graph_search")
        .expect("search tool should be advertised");
    let fields = &search["inputSchema"]["properties"];
    for key in ["detail", "profile", "layer", "context_limit"] {
        assert!(fields.get(key).is_none());
    }
    for key in ["kind", "path", "query", "label"] {
        assert_eq!(fields[key]["type"], "string");
    }
    assert_eq!(fields["limit"]["maximum"], 1000);
    assert_eq!(search["inputSchema"]["required"], json!([]));
    let context = tools.iter().find(|t| t["name"] == "graph_context").unwrap();
    assert_eq!(
        context["inputSchema"]["properties"]["node_id"]["required"],
        json!(["path", "tree_key", "ordinal"])
    );
    assert_eq!(
        context["inputSchema"]["properties"]["relation"]["enum"],
        json!(["current", "parent", "ancestors", "children", "siblings"])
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
fn public_tools_reject_additional_properties_and_retired_operations() {
    let specs = generate_mcp_specs().unwrap();
    for item in specs["tools"].as_array().unwrap() {
        assert_ne!(item["name"], "graph_change_impact");
        assert_ne!(item["name"], "graph_architecture_queries");
        assert_eq!(item["inputSchema"]["additionalProperties"], false);
        for key in [
            "profile",
            "layer",
            "statement",
            "parameters",
            "node_type",
            "max_depth",
        ] {
            assert!(item["inputSchema"]["properties"].get(key).is_none());
        }
    }
}
