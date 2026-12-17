use super::*;
impl Supervision {
    pub(super) fn poll(
        &mut self,
        listener: &TcpListener,
        child: &mut platform::Contained,
        nonce: &str,
    ) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_write_timeout(Some(Duration::from_millis(100)));
                match read_control_frame(&mut stream)
                    .and_then(|b| serde_json::from_slice::<Control>(&b).map_err(err))
                {
                    Ok(c) if c.nonce == nonce => {
                        let reply = self.dispatch(&c.command, child);
                        let _ = stream.write_all(reply);
                    }
                    _ => {
                        let _ = stream.write_all(b"ERR\n");
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => self.supervision_error = Some(err(e)),
        }
    }
}
