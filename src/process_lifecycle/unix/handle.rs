use super::*;
impl Contained {
    pub fn id(&self) -> u32 {
        self.child.id()
    }
    pub fn start(&mut self) -> Result<(), String> {
        if let Some(mut gate) = self.gate.take() {
            gate.write_all(b"S").map_err(err)?;
        }
        Ok(())
    }
}

impl Drop for Contained {
    fn drop(&mut self) {
        if !self.teardown_attempted {
            let _ = self.teardown(Instant::now() + DEADLINE);
        }
    }
}
