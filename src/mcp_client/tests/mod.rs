use super::*;
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;

#[test]
fn endpoint_validation_rejects_non_loopback_and_wrong_path() {
    assert!(endpoint_port("http://localhost:41000/mcp").is_err());
    assert!(endpoint_port("http://127.0.0.1:41000/other").is_err());
    assert_eq!(endpoint_port("http://127.0.0.1:41000/mcp").unwrap(), 41000);
}

fn fake_mcp_server() -> (String, mpsc::Receiver<String>, thread::JoinHandle<()>) {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let (sender, receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut byte = [0_u8; 1];
        while !request.windows(4).any(|window| window == b"\r\n\r\n") {
            if stream.read_exact(&mut byte).is_err() {
                return;
            }
            request.push(byte[0]);
        }
        let head = String::from_utf8_lossy(&request).into_owned();
        let content_length = head
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse::<usize>().ok())
                    .flatten()
            })
            .unwrap_or(0);
        let body_start = request.len();
        request.resize(body_start + content_length, 0);
        if stream.read_exact(&mut request[body_start..]).is_err() {
            return;
        }
        sender.send(head).unwrap();
        let body = br#"{"jsonrpc":"2.0","id":2,"result":{"structuredContent":{"ok":true}}}"#;
        write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .unwrap();
        stream.write_all(body).unwrap();
    });
    (format!("http://127.0.0.1:{port}/mcp"), receiver, worker)
}

fn hook_timeout_header(request: &str) -> Option<u64> {
    request.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case(HOOK_TIMEOUT_HEADER)
            .then(|| value.trim().parse::<u64>().ok())
            .flatten()
    })
}

fn test_session(endpoint: String) -> McpLoopbackSession {
    McpLoopbackSession {
        endpoint,
        session_id: "test-session".to_string(),
    }
}

#[test]
fn hook_tool_calls_send_clamped_remaining_deadline_and_regular_calls_omit_it() {
    let (endpoint, request, worker) = fake_mcp_server();
    test_session(endpoint)
        .call_tool_with_deadline(
            "graph_health",
            json!({}),
            None,
            Duration::from_secs(2),
            Instant::now() + Duration::from_secs(5),
        )
        .unwrap();
    let clamped = hook_timeout_header(&request.recv().unwrap()).unwrap();
    worker.join().unwrap();
    assert!((1..=900).contains(&clamped));
    assert!(clamped >= 800, "expected the 900 ms cap, got {clamped} ms");

    let (endpoint, request, worker) = fake_mcp_server();
    test_session(endpoint)
        .call_tool_with_deadline(
            "graph_search",
            json!({}),
            None,
            Duration::from_secs(1),
            Instant::now() + Duration::from_millis(180),
        )
        .unwrap();
    let remaining = hook_timeout_header(&request.recv().unwrap()).unwrap();
    worker.join().unwrap();
    assert!((1..=180).contains(&remaining));

    let (endpoint, request, worker) = fake_mcp_server();
    test_session(endpoint)
        .call_tool("graph_health", json!({}), None, Duration::from_secs(1))
        .unwrap();
    let regular = request.recv().unwrap();
    worker.join().unwrap();
    assert_eq!(hook_timeout_header(&regular), None);
}

#[test]
fn expired_hook_budget_does_not_connect() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let endpoint = format!(
        "http://127.0.0.1:{}/mcp",
        listener.local_addr().unwrap().port()
    );
    let error = test_session(endpoint)
        .call_tool_with_deadline(
            "graph_search",
            json!({}),
            None,
            Duration::from_secs(2),
            Instant::now() - Duration::from_millis(1),
        )
        .unwrap_err();
    assert!(error.contains("deadline"));
    assert!(matches!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    ));
}

#[test]
fn trickled_response_cannot_extend_the_elapsed_deadline() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    let worker = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut byte = [0_u8; 1];
        while !request.windows(4).any(|window| window == b"\r\n\r\n") {
            if stream.read_exact(&mut byte).is_err() {
                return;
            }
            request.push(byte[0]);
        }
        let body = br#"{"value":"a deliberately slow response"}"#;
        let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
        if stream.write_all(head.as_bytes()).is_err() {
            return;
        }
        for byte in body {
            thread::sleep(Duration::from_millis(55));
            if stream.write_all(&[*byte]).is_err() {
                return;
            }
        }
    });
    let started = Instant::now();
    let result = loopback_http_json_request(
        &format!("http://127.0.0.1:{port}/mcp"),
        "GET",
        "/health",
        &[],
        None,
        Duration::from_millis(250),
    );
    let elapsed = started.elapsed();
    assert!(result.is_err(), "slow response unexpectedly completed");
    assert!(
        elapsed < Duration::from_millis(750),
        "deadline took {elapsed:?}"
    );
    worker.join().unwrap();
}

#[test]
fn zero_timeout_does_not_connect() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let endpoint = format!(
        "http://127.0.0.1:{}/mcp",
        listener.local_addr().unwrap().port()
    );
    let error = loopback_http_json_request(&endpoint, "GET", "/health", &[], None, Duration::ZERO)
        .unwrap_err();
    assert!(error.contains("deadline"));
    assert!(matches!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    ));
}
#[test]
fn response_headers_are_normalized_without_altering_json() {
    let response =
        response::parse(b"HTTP/1.1 201 Created\r\nMcp-Session-Id: Session-A\r\n\r\n{\"ok\":true}")
            .unwrap();
    assert_eq!(response.status, 201);
    assert_eq!(response.headers["mcp-session-id"], "Session-A");
    assert_eq!(response.payload["ok"], true);
}
#[test]
fn framing_checks_bounds_and_chunked_precedence() {
    assert!(framing::end(4, usize::MAX).is_err());
    assert_eq!(
        framing::end(4, MAX_RESPONSE_BYTES - 4).unwrap(),
        MAX_RESPONSE_BYTES
    );
    assert_eq!(
        framing::body_length(
            "HTTP/1.1 200 OK\r\nContent-Length: 42\r\nTransfer-Encoding: gzip, Chunked"
        ),
        None
    );
}
#[test]
fn health_requires_a_root_when_checking_identity() {
    assert!(
        repository::verify(&json!({"structuredContent":{}}), Path::new("."))
            .unwrap_err()
            .contains("did not include repository root")
    );
    assert!(repository::verify(
        &json!({"structuredContent":{"repo_root":"."}}),
        Path::new(".")
    )
    .is_ok());
}
