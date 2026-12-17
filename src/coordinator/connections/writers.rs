use super::super::transport::{write_frame_until, CoordinatorReply};
use super::super::COORDINATOR_FRAME_TIMEOUT;
use super::*;
use std::{thread, time::Instant};
impl ConnectionRegistry {
    pub(in crate::coordinator) fn send_response(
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
            self.track_writer(writer);
        }
    }
    fn track_writer(&self, writer: JoinHandle<()>) {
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
    pub(in crate::coordinator) fn join_writers(&self) {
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
