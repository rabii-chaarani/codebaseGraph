use super::*;
impl WatchOptions {
    pub(super) fn setting(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        match args[index].as_str() {
            "--watch-backend" => self.backend = values::backend(args, index)?,
            "--poll-ms" => self.poll_ms = values::number(args, index)?,
            "--debounce-ms" => self.debounce_ms = values::number(args, index)?,
            "--max-iterations" => self.max_iterations = Some(values::number(args, index)?),
            _ => return Ok(false),
        }
        Ok(true)
    }
}
