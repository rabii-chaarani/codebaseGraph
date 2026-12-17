use super::*;
impl Contained {
    pub fn teardown(&mut self, deadline: Instant) -> Result<std::process::ExitStatus, String> {
        self.teardown_attempted = true;
        self.gate.take();
        self.writer.take();
        // This direct child has deliberately not been reaped: its process group ID
        // cannot be recycled until the writer proof says all descendants are gone.
        loop {
            // A normally exited group can contain only its unreaped leader.
            // Darwin may reject signalling that group, although EOF already
            // proves that no descendant retains a writer.
            if self.finished()? {
                return self.child.wait().map_err(err);
            }

            let signalled = signal::kill_group(self.child.id());
            if self.finished()? {
                return self.child.wait().map_err(err);
            }
            signalled?;
            if Instant::now() >= deadline {
                return Err(format!("writers remain for {}", self.proof.build_id));
            }
            thread::sleep(TICK);
        }
    }
}
