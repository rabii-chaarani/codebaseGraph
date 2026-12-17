use super::*;
use std::collections::BTreeMap;

fn test_options() -> McpHttpOptions {
    McpHttpOptions {
        serve: super::super::options::McpServeOptions::parse(&[], "").unwrap(),
        host: "127.0.0.1".into(),
        port: 0,
        endpoint_path: "/mcp".into(),
        allow_remote: false,
        auth_token: None,
    }
}

#[test]
fn fast_reader_receives_large_response_within_write_deadline() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        serve_http_dispatcher(listener, &test_options(), Some(1), |_, _| {
            Some(ControlResponse {
                response: HttpResponse::json(200, json!({"padding": "x".repeat(4 * 1024 * 1024)})),
                shutdown_after_response: false,
            })
        })
        .unwrap();
    });
    let mut client = TcpStream::connect(address).unwrap();
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    client.write_all(b"GET /large HTTP/1.1\r\n\r\n").unwrap();
    let mut response = Vec::new();
    client.read_to_end(&mut response).unwrap();
    server.join().unwrap();
    let split = find_header_end(&response).unwrap() + 4;
    let expected = serde_json::to_vec(&json!({"padding": "x".repeat(4 * 1024 * 1024)})).unwrap();
    assert!(
        &response[split..] == expected.as_slice(),
        "large response body differs from the fixture"
    );
}

#[test]
fn slow_reader_does_not_block_other_responses_and_is_released() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let (done_tx, done_rx) = mpsc::channel();
    let server = thread::spawn(move || {
        let result = serve_http_dispatcher(listener, &test_options(), Some(2), |request, _| {
            let payload = if request.path == "/large" {
                json!({"padding": "x".repeat(16 * 1024 * 1024)})
            } else {
                json!({"ok":true})
            };
            Some(ControlResponse {
                response: HttpResponse::json(200, payload),
                shutdown_after_response: false,
            })
        });
        done_tx.send(result).unwrap();
    });
    let mut slow = TcpStream::connect(address).unwrap();
    slow.write_all(b"GET /large HTTP/1.1\r\n\r\n").unwrap();
    slow.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut first_response_byte = [0; 1];
    slow.read_exact(&mut first_response_byte).unwrap();
    assert_eq!(first_response_byte[0], b'H');
    let mut fast = TcpStream::connect(address).unwrap();
    fast.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
    fast.write_all(b"GET /ping HTTP/1.1\r\n\r\n").unwrap();
    let mut response = String::new();
    fast.read_to_string(&mut response).unwrap();
    assert!(response.contains("\"ok\":true"));
    done_rx
        .recv_timeout(Duration::from_secs(4))
        .unwrap()
        .unwrap();
    server.join().unwrap();
}

fn stream_pair() -> (TcpStream, TcpStream) {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind ephemeral port");
    let client = TcpStream::connect(listener.local_addr().expect("listener address"))
        .expect("connect to ephemeral port");
    let (server, _) = listener.accept().expect("accept client");
    server
        .set_nonblocking(true)
        .expect("configure nonblocking server stream");
    (server, client)
}

fn graph_search_request() -> HttpRequest {
    HttpRequest {
            method: "POST".to_string(),
            path: "/mcp".to_string(),
            headers: BTreeMap::new(),
            body: serde_json::to_vec(&json!({
                "jsonrpc":"2.0",
                "id":77,
                "method":"tools/call",
                "params":{"name":"graph_search","arguments":{"output_format":"json","include_structured_content":true}}
            }))
            .expect("serialize graph request"),
            body_too_large: false,
        }
}

#[test]
fn header_parser_preserves_absolute_content_length_without_body_buffering() {
    let head =
        parse_http_head(b"POST /mcp HTTP/1.1\r\nHost: localhost\r\nContent-Length: 42\r\n\r\n")
            .expect("valid HTTP head");
    assert_eq!(head.method, "POST");
    assert_eq!(head.path, "/mcp");
    assert_eq!(head.content_length, 42);
}

#[test]
fn header_parser_rejects_malformed_content_length() {
    let error = parse_http_head(b"POST /mcp HTTP/1.1\r\nContent-Length: later\r\n\r\n")
        .expect_err("invalid content length must fail");
    assert_eq!(error, "Content-Length must be an integer");
}

#[test]
fn partial_headers_and_bodies_expire_from_connection_acceptance() {
    let (server, _client) = stream_pair();
    let mut partial_header = Connection::new(1, server);
    partial_header
        .request_bytes
        .extend_from_slice(b"POST /mcp HTTP/1.1\r\n");
    partial_header.accepted_at = Instant::now() - HEADER_TIMEOUT - Duration::from_millis(1);
    assert!(matches!(
        read_request_tick(&mut partial_header, Instant::now()),
        ReadProgress::Respond(HttpResponse { status: 408, .. })
    ));

    let (server, _client) = stream_pair();
    let mut partial_body = Connection::new(2, server);
    partial_body.request_bytes = b"POST /mcp HTTP/1.1\r\nContent-Length: 4\r\n\r\nabc".to_vec();
    partial_body.header_end = Some(partial_body.request_bytes.len() - 3);
    partial_body.content_length = Some(4);
    partial_body.accepted_at = Instant::now() - REQUEST_TIMEOUT - Duration::from_millis(1);
    assert!(matches!(
        read_request_tick(&mut partial_body, Instant::now()),
        ReadProgress::Respond(HttpResponse { status: 408, .. })
    ));
}

#[test]
fn response_deadline_is_absolute_even_when_a_peer_never_reads() {
    let (server, _client) = stream_pair();
    let mut connection = Connection::new(3, server);
    connection.response_bytes = Some(vec![b'x'; MAX_WRITE_PER_TICK * 4]);
    connection.response_ready_at =
        Some(Instant::now() - RESPONSE_TIMEOUT - Duration::from_millis(1));
    assert!(response_deadline_expired(&connection, Instant::now()));
}

#[test]
fn late_execution_result_is_discarded_after_its_deadline() {
    let (server, _client) = stream_pair();
    let request = graph_search_request();
    let mut connection = Connection::new(4, server);
    connection.waiting_job = Some(WaitingJob {
        deadline: Some(Instant::now() - Duration::from_millis(1)),
        request,
    });
    let (sender, receiver) = mpsc::channel();
    sender
        .send(WorkerResult {
            connection_id: 4,
            response: HttpResponse::json(200, json!({"result":"late success"})),
        })
        .expect("queue completed worker result");
    let mut active = Some(4);
    let expired = drain_worker_results(
        &receiver,
        std::slice::from_mut(&mut connection),
        &mut active,
        Instant::now(),
    );
    assert_eq!(expired, 1);
    assert_eq!(active, None);
    let response = String::from_utf8_lossy(
        connection
            .response_bytes
            .as_ref()
            .expect("deadline response"),
    );
    assert!(response.contains("deadline_exceeded"));
    assert!(!response.contains("late success"));
}
#[test]
fn request_target_drops_query_only() {
    assert_eq!(
        head::request_target("POST /mcp?debug=1 HTTP/1.1"),
        ("POST".to_owned(), "/mcp".to_owned())
    );
}
#[cfg(test)]
#[test]
fn pending_result_expires_at_the_deadline() {
    let (server, _client) = stream_pair();
    let mut c = Connection::new(77, server);
    let now = Instant::now();
    c.waiting_job = Some(WaitingJob {
        deadline: Some(now),
        request: graph_search_request(),
    });
    assert!(results::expire(&mut c, now));
    assert!(!results::expire(&mut c, now));
}
#[cfg(test)]
#[test]
fn shutdown_waits_for_active_execution() {
    let mut dispatcher = Dispatcher {
        shutting_down: true,
        active_job: Some(1),
        ..Default::default()
    };
    assert!(!dispatcher.done(None));
    dispatcher.active_job = None;
    assert!(dispatcher.done(None));
}
