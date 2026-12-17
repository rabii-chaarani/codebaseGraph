use super::*;
impl Supervision {
    pub(super) fn dispatch(
        &mut self,
        command: &str,
        child: &mut platform::Contained,
    ) -> &'static [u8] {
        if command == "START" {
            if !self.started {
                match child.start() {
                    Ok(()) => self.started = true,
                    Err(e) => self.supervision_error = Some(e),
                }
            }
        } else if command.starts_with("CANCEL ") {
            self.cancelled = true;
        } else if command != "PING" {
            return b"ERR\n";
        }
        b"OK\n"
    }
}
