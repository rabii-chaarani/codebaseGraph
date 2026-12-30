use super::*;
impl PreparedChild {
    #[cfg(test)]
    pub fn wait(&mut self) -> Result<ExitOutcome, String> {
        loop {
            if let Some(o) = self.try_wait()? {
                return Ok(o);
            }
            thread::sleep(TICK)
        }
    }
    pub fn terminate(&mut self, reason: &str) -> Result<ExitOutcome, String> {
        control(&self.descriptor, &format!("CANCEL {reason}"))?;
        let deadline = Instant::now() + DEADLINE + Duration::from_secs(1);
        loop {
            if let Some(o) = self.try_wait()? {
                return Ok(o);
            }
            if Instant::now() >= deadline {
                return Err("containment_unknown: guardian teardown deadline expired".into());
            }
            thread::sleep(TICK)
        }
    }
}
