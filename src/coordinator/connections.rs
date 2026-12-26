mod streams;
mod writers;
use std::net::TcpStream;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
#[derive(Debug, Default)]
pub(super) struct ConnectionRegistry {
    next_id: AtomicU64,
    streams: Mutex<std::collections::HashMap<u64, TcpStream>>,
    writers: Mutex<Vec<JoinHandle<()>>>,
}

#[derive(Debug)]
pub(super) struct ConnectionPermit {
    pub(super) registry: Arc<ConnectionRegistry>,
    id: u64,
}
