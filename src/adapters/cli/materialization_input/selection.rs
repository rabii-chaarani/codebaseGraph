use super::*;
impl MaterializeOptions {
    pub(super) fn apply_selection(
        &mut self,
        args: &[String],
        index: usize,
    ) -> Result<bool, String> {
        let name = args[index].as_str();
        let value = |what: &str| {
            args.get(index + 1)
                .cloned()
                .ok_or_else(|| format!("{name} requires a {what}"))
        };
        match name {
            "--git-base" => {
                self.input.git_base = Some(value("revision")?);
                self.input.git_diff = true;
            }
            "--mode" => self.input.mode = value("value")?,
            "--include" => self.input.include_patterns.push(value("glob pattern")?),
            "--exclude" => self.input.exclude_patterns.push(value("glob pattern")?),
            _ => return Ok(false),
        }
        Ok(true)
    }
}
