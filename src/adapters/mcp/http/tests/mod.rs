use super::session::create_session_with;
use super::*;
use serde_json::json;

fn request_with_timeout(timeout: &str, tool_name: &str) -> HttpRequest {
    let mut request = HttpRequest {
        method: "POST".to_string(),
        path: "/mcp".to_string(),
        headers: BTreeMap::from([(HOOK_TIMEOUT_HEADER.to_string(), timeout.to_string())]),
        body: Vec::new(),
        body_too_large: false,
    };
    request.body = serde_json::to_vec(&json!({
        "jsonrpc":"2.0",
        "id":1,
        "method":"tools/call",
        "params":{"name":tool_name,"arguments":{"query":"term"}}
    }))
    .expect("JSON value serializes");
    request
}

fn session_request(headers: &[(&str, &str)], payload: serde_json::Value) -> HttpRequest {
    let headers = headers
        .iter()
        .map(|(name, value)| (name.to_ascii_lowercase(), value.to_string()))
        .collect();
    HttpRequest {
        method: "POST".to_string(),
        path: "/mcp".to_string(),
        headers,
        body: serde_json::to_vec(&payload).expect("JSON value serializes"),
        body_too_large: false,
    }
}

#[test]
fn hook_deadline_is_clamped_and_includes_time_spent_receiving() {
    let request = request_with_timeout("5000", "graph_search");
    let message = json!({"id":1,"method":"tools/call","params":{"name":"graph_search"}});
    let accepted_at = Instant::now();
    let context = request_execution_context(&request, &message, accepted_at)
        .expect("supported hook deadline");
    let remaining = context
        .remaining()
        .expect("fresh budget")
        .expect("budget is set");
    assert!(remaining <= MAX_HOOK_TIMEOUT);

    let expired_at = Instant::now() - MAX_HOOK_TIMEOUT - Duration::from_millis(1);
    let expired =
        request_execution_context(&request, &message, expired_at).expect("supported hook deadline");
    assert_eq!(expired.remaining().unwrap_err().code, "deadline_exceeded");
}

#[test]
fn hook_deadline_rejects_malformed_or_unbounded_tools() {
    let message = json!({"id":1,"method":"tools/call","params":{"name":"graph_search"}});
    let malformed = request_with_timeout("soon", "graph_search");
    assert_eq!(
        request_execution_context(&malformed, &message, Instant::now())
            .unwrap_err()
            .status,
        400
    );

    let unsupported = request_with_timeout("100", "graph_context");
    let message = json!({"id":1,"method":"tools/call","params":{"name":"graph_context"}});
    assert_eq!(
        request_execution_context(&unsupported, &message, Instant::now())
            .unwrap_err()
            .status,
        400
    );
}

#[test]
fn session_id_entropy_failure_returns_internal_error_without_inserting_session() {
    let mut state = McpHttpState::default();
    let existing = super::super::McpSession {
        protocol_version: Some("2025-11-25".to_string()),
        initialized: true,
    };
    state
        .sessions
        .insert("existing-session".to_string(), existing);

    let response = create_session_with(&mut state, json!(71), |_| Err::<(), _>(()))
        .expect_err("entropy failure must reject allocation");

    assert_eq!(response.status, 500);
    assert_eq!(response.payload["id"], json!(71));
    assert_eq!(response.payload["error"]["code"], -32603);
    assert_eq!(state.sessions.len(), 1);
    assert_eq!(
        state.sessions["existing-session"]
            .protocol_version
            .as_deref(),
        Some("2025-11-25")
    );
    assert!(state.sessions["existing-session"].initialized);
}

#[test]
fn session_id_collision_returns_internal_error_without_overwriting_session() {
    let mut state = McpHttpState::default();
    let collision_id = format!("native-http-session-{}", "ab".repeat(32));
    let existing = super::super::McpSession {
        protocol_version: Some("2025-11-25".to_string()),
        initialized: true,
    };
    state.sessions.insert(collision_id.clone(), existing);

    let response = create_session_with(&mut state, json!(72), |bytes| {
        bytes.fill(0xab);
        Ok::<(), ()>(())
    })
    .expect_err("ID collision must reject allocation");

    assert_eq!(response.status, 500);
    assert_eq!(response.payload["id"], json!(72));
    assert_eq!(response.payload["error"]["code"], -32603);
    assert_eq!(state.sessions.len(), 1);
    assert_eq!(
        state.sessions[&collision_id].protocol_version.as_deref(),
        Some("2025-11-25")
    );
    assert!(state.sessions[&collision_id].initialized);
}

#[test]
fn deferred_tool_admission_classifies_missing_unknown_valid_and_removed_sessions() {
    let options = McpHttpOptions::parse(&[], "").expect("default HTTP options");
    let mut state = McpHttpState::default();
    let initialize = handle_mcp_http_request(
        &options,
        &mut state,
        session_request(
            &[("mcp-protocol-version", "2025-11-25")],
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {"protocolVersion": "2025-11-25"},
            }),
        ),
    );
    assert_eq!(initialize.status, 200);
    let session_id = initialize
        .headers
        .iter()
        .find(|(name, _)| name == "Mcp-Session-Id")
        .map(|(_, value)| value.clone())
        .expect("initialize returns a session ID");

    let payload = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/call",
        "params": {"name": "graph_health", "arguments": {}},
    });
    let missing_request = session_request(&[], payload.clone());
    let missing = prepare_deferred_tool_call(&options, &state, &missing_request, Instant::now())
        .expect_err("missing session is rejected before admission");
    assert_eq!(missing.status, 400);
    assert_eq!(missing.payload["error"]["code"], -32002);
    assert_eq!(missing.payload["id"], 2);

    let unknown_request = session_request(
        &[("mcp-session-id", "native-http-session-unknown")],
        payload.clone(),
    );
    let unknown = prepare_deferred_tool_call(&options, &state, &unknown_request, Instant::now())
        .expect_err("unknown session is rejected before admission");
    assert_eq!(unknown.status, 404);
    assert_eq!(unknown.payload["error"]["code"], -32002);
    assert_eq!(unknown.payload["id"], 2);

    let valid_request = session_request(&[("mcp-session-id", session_id.as_str())], payload);
    assert!(
        prepare_deferred_tool_call(&options, &state, &valid_request, Instant::now())
            .expect("valid session passes admission checks")
            .is_some()
    );

    state.sessions.remove(&session_id);
    let removed = prepare_deferred_tool_call(&options, &state, &valid_request, Instant::now())
        .expect_err("removed session is rejected before admission");
    assert_eq!(removed.status, 404);
    assert_eq!(removed.payload["error"]["code"], -32002);
    assert_eq!(removed.payload["id"], 2);
}
