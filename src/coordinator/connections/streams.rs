use super::super::COORDINATOR_MAX_CONNECTIONS;
use super::*;
impl ConnectionRegistry {
    pub(in crate::coordinator) fn register(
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

    pub(in crate::coordinator) fn close_all(&self) {
        let streams = self
            .streams
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for stream in streams.values() {
            let _ = stream.shutdown(std::net::Shutdown::Both);
        }
    }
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
