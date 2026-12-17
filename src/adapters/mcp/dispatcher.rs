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

impl ExecutionWorker {
    fn start(options: McpHttpOptions) -> Result<Self, String> {
        let (sender, jobs) = mpsc::sync_channel(1);
        let (results, receiver) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("mcp-http-executor".to_string())
            .spawn(move || execution_worker_loop(options, jobs, results))
            .map_err(|error| format!("failed to start MCP HTTP execution worker: {error}"))?;
        Ok(Self {
            sender,
            receiver,
            thread: Some(thread),
        })
    }

    fn stop_and_join(&mut self) {
        let _ = self.sender.send(WorkerMessage::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for ExecutionWorker {
    fn drop(&mut self) {
        self.stop_and_join();
    }
}

fn execution_worker_loop(
    options: McpHttpOptions,
    jobs: Receiver<WorkerMessage>,
    results: Sender<WorkerResult>,
) {
    while let Ok(message) = jobs.recv() {
        match message {
            WorkerMessage::Stop => break,
            WorkerMessage::Execute(job) => {
                let response = catch_unwind(AssertUnwindSafe(|| {
                    let mut state = job.state;
                    handle_mcp_http_request_with_context(
                        &options,
                        &mut state,
                        job.request,
                        job.message,
                        job.context,
                    )
                }))
                .unwrap_or_else(|_| {
                    HttpResponse::json(500, json!({"error":"MCP execution worker failed"}))
                });
                let _ = results.send(WorkerResult {
                    connection_id: job.connection_id,
                    response,
                });
            }
        }
    }
}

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

        let now = Instant::now();
        for connection in &mut connections {
            let expired_request = connection
                .waiting_job
                .as_ref()
                .filter(|waiting| waiting.deadline.is_some_and(|deadline| now >= deadline))
                .map(|waiting| waiting.request.clone());
            if connection.response_bytes.is_none() {
                if let Some(request) = expired_request {
                    connection.waiting_job = None;
                    connection.set_response(deadline_tool_response(&request), now);
                    deadline_expirations = deadline_expirations.saturating_add(1);
                }
            }
            if connection.response_bytes.is_none() {
                continue;
            }
            if response_deadline_expired(connection, now) {
                connection.close = true;
                deadline_expirations = deadline_expirations.saturating_add(1);
                continue;
            }
            let Some(bytes) = connection.response_bytes.as_ref() else {
                continue;
            };
            let end = (connection.response_offset + MAX_WRITE_PER_TICK).min(bytes.len());
            match connection
                .stream
                .write(&bytes[connection.response_offset..end])
            {
                Ok(0) => connection.close = true,
                Ok(written) => {
                    made_progress = true;
                    connection.response_offset += written;
                    if connection.response_offset == bytes.len() {
                        connection.close = true;
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {}
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => connection.close = true,
            }
        }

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

fn drain_worker_results(
    receiver: &Receiver<WorkerResult>,
    connections: &mut [Connection],
    active_job: &mut Option<u64>,
    now: Instant,
) -> u64 {
    let mut expired = 0_u64;
    while let Ok(result) = receiver.try_recv() {
        if *active_job == Some(result.connection_id) {
            *active_job = None;
        }
        if let Some(connection) = connections
            .iter_mut()
            .find(|connection| connection.id == result.connection_id)
        {
            if connection.response_bytes.is_none() {
                let expired_wait = connection
                    .waiting_job
                    .as_ref()
                    .and_then(|waiting| waiting.deadline)
                    .is_some_and(|deadline| now >= deadline);
                if expired_wait {
                    let request = connection
                        .waiting_job
                        .as_ref()
                        .map(|waiting| waiting.request.clone());
                    connection.waiting_job = None;
                    if let Some(request) = request {
                        connection.set_response(deadline_tool_response(&request), now);
                    }
                    expired = expired.saturating_add(1);
                } else {
                    connection.waiting_job = None;
                    connection.set_response(result.response, now);
                }
            }
        }
    }
    expired
}

fn response_deadline_expired(connection: &Connection, now: Instant) -> bool {
    connection
        .response_ready_at
        .is_some_and(|ready| now.saturating_duration_since(ready) >= RESPONSE_TIMEOUT)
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
