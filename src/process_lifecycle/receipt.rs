use super::*;
impl PreparedChild {
    pub fn try_wait(&mut self) -> Result<Option<ExitOutcome>, String> {
        if let Some(outcome) = &self.outcome {
            return Ok(self
                .guardian
                .try_wait()
                .map_err(err)?
                .map(|_| outcome.clone()));
        }
        match fs::read(self.descriptor.lifecycle_dir.join("receipt.json")) {
            Ok(bytes) => {
                let outcome: ExitOutcome = serde_json::from_slice(&bytes).map_err(err)?;
                self.outcome = Some(outcome.clone());
                Ok(self.guardian.try_wait().map_err(err)?.map(|_| outcome))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if let Some(status) = self.guardian.try_wait().map_err(err)? {
                    return Err(format!(
                        "guardian exited {status} without cleanup receipt; containment_unknown"
                    ));
                }
                Ok(None)
            }
            Err(e) => Err(err(e)),
        }
    }
}
