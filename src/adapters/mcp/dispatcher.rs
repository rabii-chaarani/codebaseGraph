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
mod connection;
#[derive(Default)]
struct Dispatcher {
    sessions: McpHttpState,
    connections: Vec<Connection>,
    next_connection_id: u64,
    handled_requests: usize,
    active_job: Option<u64>,
    overload_rejections: u64,
    deadline_expirations: u64,
    shutting_down: bool,
}
type Control<'a> = dyn FnMut(&HttpRequest, DispatcherSnapshot) -> Option<ControlResponse> + 'a;
mod accept;
mod cycle;
mod dispatch;
mod enqueue;
mod ready;
mod shutdown;
mod snapshot;
mod submit;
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
    let mut dispatcher = Dispatcher {
        next_connection_id: 1,
        ..Default::default()
    };
    let result = dispatcher.run(listener, options, max_requests, &mut control, &worker);
    worker.stop_and_join();
    result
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

#[cfg(test)]
mod tests;
