use super::*;
impl Dispatcher {
    pub(super) fn accept(&mut self, listener: &TcpListener) -> Result<bool, String> {
        let mut made_progress = false;
        for _ in 0..MAX_ACCEPTS_PER_TICK {
            match listener.accept() {
                Ok((stream, _)) => {
                    made_progress = true;
                    if self.connections.len() >= MAX_CONNECTIONS {
                        self.overload_rejections = self.overload_rejections.saturating_add(1);
                        drop(stream);
                        continue;
                    }
                    if stream.set_nonblocking(true).is_err() {
                        drop(stream);
                        continue;
                    }
                    self.connections
                        .push(Connection::new(self.next_connection_id, stream));
                    self.next_connection_id = self.next_connection_id.wrapping_add(1).max(1);
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => break,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(format!("failed to accept MCP HTTP request: {error}")),
            }
        }
        Ok(made_progress)
    }
}
