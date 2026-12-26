use super::*;
impl Contained {
    pub(super) fn acknowledge(mut self) -> Result<Self, String> {
        let deadline = Instant::now() + DEADLINE;
        while !self.proof.lifecycle_dir.join("inherited.ack").exists() {
            if self.exited()? || Instant::now() >= deadline {
                let _ = self.teardown(Instant::now() + DEADLINE);
                return Err(
                    "contained worker failed inheritance acknowledgement before START".into(),
                );
            }
            thread::sleep(TICK);
        }
        self.writer.take();
        Ok(self)
    }
}
