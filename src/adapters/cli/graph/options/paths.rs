use super::*;
impl Paths {
    pub(super) fn consume(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        let (field, name) = match args[index].as_str() {
            "--repo-root" | "--source-root" => (&mut self.root, "--repo-root"),
            "--config" => (&mut self.config, "--config"),
            "--db" => (&mut self.db, "--db"),
            "--manifest" => (&mut self.manifest, "--manifest"),
            _ => return Ok(false),
        };
        let value = args
            .get(index + 1)
            .ok_or_else(|| format!("{name} requires a path"))?;
        *field = Some(PathBuf::from(value));
        Ok(true)
    }
}
