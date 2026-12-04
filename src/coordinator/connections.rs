use super::transport::{write_frame_until, CoordinatorReply};
use super::{COORDINATOR_FRAME_TIMEOUT, COORDINATOR_MAX_CONNECTIONS};
use std::net::TcpStream;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Instant;

#[derive(Debug, Default)]
pub(super) struct ConnectionRegistry {
    next_id: AtomicU64,
    streams: Mutex<std::collections::HashMap<u64, TcpStream>>,
    writers: Mutex<Vec<JoinHandle<()>>>,
}

impl ConnectionRegistry {
    pub(super) fn register(
        self: &Arc<Self>,
        stream: &TcpStream,
    ) -> std::io::Result<ConnectionPermit> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let mut streams = self
            .streams
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if streams.len() >= COORDINATOR_MAX_CONNECTIONS {
            return Err(std::io::Error::new(
                std::io::ErrorKind::WouldBlock,
                "repository coordinator connection limit reached",
            ));
        }
        streams.insert(id, stream.try_clone()?);
        Ok(ConnectionPermit {
            registry: Arc::clone(self),
            id,
        })
    }

    pub(super) fn close_all(&self) {
        let streams = self
            .streams
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for stream in streams.values() {
            let _ = stream.shutdown(std::net::Shutdown::Both);
        }
    }

    pub(super) fn send_response(
        self: &Arc<Self>,
        mut stream: TcpStream,
        reply: CoordinatorReply,
        connection: ConnectionPermit,
    ) {
        let writer = thread::Builder::new()
            .name("codebase-graph-coordinator-response".to_string())
            .spawn(move || {
                let _ = write_frame_until(
                    &mut stream,
                    &reply,
                    Instant::now() + COORDINATOR_FRAME_TIMEOUT,
                );
                drop(connection);
            });
        if let Ok(writer) = writer {
            let mut writers = self
                .writers
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let mut index = 0;
            while index < writers.len() {
                if writers[index].is_finished() {
                    let finished = writers.swap_remove(index);
                    let _ = finished.join();
                } else {
                    index += 1;
                }
            }
            writers.push(writer);
        }
    }

    pub(super) fn join_writers(&self) {
        let writers = std::mem::take(
            &mut *self
                .writers
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        );
        for writer in writers {
            let _ = writer.join();
        }
    }
}

#[derive(Debug)]
pub(super) struct ConnectionPermit {
    pub(super) registry: Arc<ConnectionRegistry>,
    id: u64,
}

impl Drop for ConnectionPermit {
    fn drop(&mut self) {
        self.registry
            .streams
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .remove(&self.id);
    }
}
