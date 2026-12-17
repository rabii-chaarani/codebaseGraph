use super::{
    http::{
        deadline_tool_response, graph_busy_response, handle_mcp_http_request_with_context,
        prepare_deferred_tool_call, HttpRequest, HttpResponse, MAX_HTTP_BODY_BYTES,
        MAX_HTTP_HEADER_BYTES,
    },
    options::McpHttpOptions,
    state::McpHttpState,
};
use crate::api::{ExecutionContext, MAX_CONNECTIONS, POLL_INTERVAL};
use serde_json::json;
use std::{
    io,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    panic::{catch_unwind, AssertUnwindSafe},
    sync::mpsc::{self, Receiver, Sender, SyncSender, TrySendError},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const HEADER_TIMEOUT: Duration = Duration::from_secs(2);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(2);
const MAX_READ_PER_TICK: usize = 8 * 1024;
const MAX_WRITE_PER_TICK: usize = 16 * 1024;
const MAX_ACCEPTS_PER_TICK: usize = MAX_CONNECTIONS;

#[derive(Clone, Copy, Debug)]
pub(crate) struct DispatcherSnapshot {
    pub(crate) admitted_connections: usize,
    pub(crate) active_operation: Option<bool>,
    pub(crate) overload_rejections: u64,
    pub(crate) deadline_expirations: u64,
}

pub(crate) struct ControlResponse {
    pub(crate) response: HttpResponse,
    pub(crate) shutdown_after_response: bool,
}

struct Connection {
    id: u64,
    stream: TcpStream,
    accepted_at: Instant,
    request_bytes: Vec<u8>,
    header_end: Option<usize>,
    content_length: Option<usize>,
    request: Option<HttpRequest>,
    waiting_job: Option<WaitingJob>,
    response_bytes: Option<Vec<u8>>,
    response_offset: usize,
    response_ready_at: Option<Instant>,
    close: bool,
}

#[derive(Clone)]
struct WaitingJob {
    deadline: Option<Instant>,
    request: HttpRequest,
}

impl Connection {
    fn new(id: u64, stream: TcpStream) -> Self {
        Self {
            id,
            stream,
            accepted_at: Instant::now(),
            request_bytes: Vec::new(),
            header_end: None,
            content_length: None,
            request: None,
            waiting_job: None,
            response_bytes: None,
            response_offset: 0,
            response_ready_at: None,
            close: false,
        }
    }

    fn set_response(&mut self, response: HttpResponse, now: Instant) {
        match encode_http_response(response) {
            Ok(bytes) => {
                self.response_bytes = Some(bytes);
                self.response_offset = 0;
                self.response_ready_at = Some(now);
            }
            Err(_) => self.close = true,
        }
    }
}

struct ExecutionJob {
    connection_id: u64,
    request: HttpRequest,
    state: McpHttpState,
    message: serde_json::Value,
    context: ExecutionContext,
}

enum WorkerMessage {
    Execute(ExecutionJob),
    Stop,
}

struct WorkerResult {
    connection_id: u64,
    response: HttpResponse,
}

struct ExecutionWorker {
    sender: SyncSender<WorkerMessage>,
    receiver: Receiver<WorkerResult>,
    thread: Option<JoinHandle<()>>,
}

mod chunk;
mod results;
mod worker;
mod writer;
use chunk::write_chunk;
use results::drain_worker_results;
#[cfg(test)]
use writer::response_deadline_expired;
pub(crate) fn serve_http_dispatcher<F>(
    listener: TcpListener,
    options: &McpHttpOptions,
    max_requests: Option<usize>,
    mut control: F,
) -> Result<(), String>
where
    F: FnMut(&HttpRequest, DispatcherSnapshot) -> Option<ControlResponse>,
{
    listener
        .set_nonblocking(true)
        .map_err(|error| format!("failed to make MCP HTTP listener nonblocking: {error}"))?;
    let mut worker = ExecutionWorker::start(options.clone())?;
    let mut sessions = McpHttpState::default();
    let mut connections = Vec::<Connection>::new();
    let mut next_connection_id = 1_u64;
    let mut handled_requests = 0_usize;
    let mut active_job = None::<u64>;
    let mut overload_rejections = 0_u64;
    let mut deadline_expirations = 0_u64;
    let mut shutting_down = false;

    let result = 'serve: loop {
        let mut made_progress = false;
        let now = Instant::now();
        deadline_expirations = deadline_expirations.saturating_add(drain_worker_results(
            &worker.receiver,
            &mut connections,
            &mut active_job,
            now,
        ));

        if !shutting_down && max_requests.is_none_or(|limit| handled_requests < limit) {
            for _ in 0..MAX_ACCEPTS_PER_TICK {
                match listener.accept() {
                    Ok((stream, _)) => {
                        made_progress = true;
                        if connections.len() >= MAX_CONNECTIONS {
                            overload_rejections = overload_rejections.saturating_add(1);
                            drop(stream);
                            continue;
                        }
                        if stream.set_nonblocking(true).is_err() {
                            drop(stream);
                            continue;
                        }
                        connections.push(Connection::new(next_connection_id, stream));
                        next_connection_id = next_connection_id.wrapping_add(1).max(1);
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => {
                        break 'serve Err(format!("failed to accept MCP HTTP request: {error}"))
                    }
                }
            }
        }

        let mut request_ids = Vec::new();
        for connection in &mut connections {
            if connection.close {
                continue;
            }
            if connection.response_bytes.is_none() && connection.waiting_job.is_none() {
                let previous_len = connection.request_bytes.len();
                match read_request_tick(connection, now) {
                    ReadProgress::Pending => {}
                    ReadProgress::Ready(request) => {
                        connection.request = Some(request);
                        request_ids.push(connection.id);
                    }
                    ReadProgress::Respond(response) => {
                        if response.status == 408 {
                            deadline_expirations = deadline_expirations.saturating_add(1);
                        }
                        connection.set_response(response, now);
                    }
                    ReadProgress::Closed => connection.close = true,
                }
                made_progress |= connection.request_bytes.len() != previous_len;
            }
        }

        for connection_id in request_ids {
            let Some(index) = connections
                .iter()
                .position(|connection| connection.id == connection_id)
            else {
                continue;
            };
            let snapshot = snapshot(
                connections.len(),
                if active_job.is_some() {
                    Some(true)
                } else {
                    coordinator_active(options)
                },
                overload_rejections,
                deadline_expirations,
            );
            let request = connections[index]
                .request
                .as_ref()
                .expect("ready request remains owned by its connection");
            if let Some(control_result) = control(request, snapshot) {
                connections[index].request = None;
                connections[index].set_response(control_result.response, Instant::now());
                handled_requests = handled_requests.saturating_add(1);
                if control_result.shutdown_after_response {
                    shutting_down = true;
                    connections.retain(|connection| {
                        connection.id == connection_id && connection.response_bytes.is_some()
                    });
                }
                continue;
            }

            match prepare_deferred_tool_call(
                options,
                &sessions,
                request,
                connections[index].accepted_at,
            ) {
                Err(response) => {
                    connections[index].request = None;
                    connections[index].set_response(response, Instant::now());
                    handled_requests = handled_requests.saturating_add(1);
                }
                Ok(None) => {
                    let request = connections[index]
                        .request
                        .take()
                        .expect("request was present during dispatch");
                    let response =
                        super::http::handle_mcp_http_request(options, &mut sessions, request);
                    connections[index].set_response(response, Instant::now());
                    handled_requests = handled_requests.saturating_add(1);
                }
                Ok(Some((message, context))) => {
                    let state = request
                        .header("mcp-session-id")
                        .and_then(|session_id| sessions.snapshot_session(session_id))
                        .expect("deferred request session was validated");
                    let request = connections[index]
                        .request
                        .take()
                        .expect("request was present during dispatch");
                    if context.remaining().is_err() {
                        connections[index]
                            .set_response(deadline_tool_response(&request), Instant::now());
                        deadline_expirations = deadline_expirations.saturating_add(1);
                        handled_requests = handled_requests.saturating_add(1);
                    } else if active_job.is_some() {
                        connections[index]
                            .set_response(graph_busy_response(&request), Instant::now());
                        handled_requests = handled_requests.saturating_add(1);
                    } else {
                        let connection_id = connections[index].id;
                        let deadline = context.deadline;
                        let job = ExecutionJob {
                            connection_id,
                            request: request.clone(),
                            state,
                            message,
                            context,
                        };
                        match worker.sender.try_send(WorkerMessage::Execute(job)) {
                            Ok(()) => {
                                active_job = Some(connection_id);
                                connections[index].waiting_job =
                                    Some(WaitingJob { deadline, request });
                                handled_requests = handled_requests.saturating_add(1);
                            }
                            Err(TrySendError::Full(WorkerMessage::Execute(job))) => {
                                connections[index].set_response(
                                    graph_busy_response(&job.request),
                                    Instant::now(),
                                );
                                handled_requests = handled_requests.saturating_add(1);
                            }
                            Err(TrySendError::Disconnected(WorkerMessage::Execute(_job))) => {
                                connections[index].set_response(
                                    HttpResponse::json(
                                        503,
                                        json!({"error":"execution worker stopped"}),
                                    ),
                                    Instant::now(),
                                );
                            }
                            Err(TrySendError::Full(WorkerMessage::Stop))
                            | Err(TrySendError::Disconnected(WorkerMessage::Stop)) => {
                                connections[index].close = true;
                            }
                        }
                    }
                }
            }
        }

        made_progress |= writer::flush(&mut connections, &mut deadline_expirations, Instant::now());
        connections.retain(|connection| !connection.close);
        deadline_expirations = deadline_expirations.saturating_add(drain_worker_results(
            &worker.receiver,
            &mut connections,
            &mut active_job,
            Instant::now(),
        ));

        let requests_done = max_requests.is_some_and(|limit| handled_requests >= limit);
        if shutting_down && active_job.is_none() && connections.is_empty() {
            break Ok(());
        }
        if requests_done && connections.is_empty() && active_job.is_none() {
            break Ok(());
        }
        if !made_progress {
            thread::sleep(POLL_INTERVAL);
        }
    };

    worker.stop_and_join();
    result
}

fn snapshot(
    admitted_connections: usize,
    active_operation: Option<bool>,
    overload_rejections: u64,
    deadline_expirations: u64,
) -> DispatcherSnapshot {
    DispatcherSnapshot {
        admitted_connections,
        active_operation,
        overload_rejections,
        deadline_expirations,
    }
}

fn coordinator_active(options: &McpHttpOptions) -> Option<bool> {
    options
        .serve
        .api
        .as_ref()
        .map_or(Some(false), |api| api.active_operation())
}

enum ReadProgress {
    Pending,
    Ready(HttpRequest),
    Respond(HttpResponse),
    Closed,
}

mod head;
mod headers;
mod reader;
mod receive;
use head::parse_http_head;
#[cfg(test)]
use headers::find_header_end;
use reader::read_request_tick;
fn request_error(status: u16, message: &str) -> HttpResponse {
    HttpResponse::json(status, json!({"error": message}))
}

fn encode_http_response(response: HttpResponse) -> Result<Vec<u8>, String> {
    let body = if response.status == 202 || response.status == 405 {
        Vec::new()
    } else {
        serde_json::to_vec(&response.payload).map_err(|error| error.to_string())?
    };
    let mut bytes = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
        response.status,
        super::http::http_reason(response.status),
        body.len()
    )
    .into_bytes();
    for (name, value) in response.headers {
        bytes.extend_from_slice(format!("{name}: {value}\r\n").as_bytes());
    }
    bytes.extend_from_slice(b"\r\n");
    bytes.extend_from_slice(&body);
    Ok(bytes)
}

#[cfg(test)]
mod tests;
