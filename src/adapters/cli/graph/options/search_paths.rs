use super::*;
impl GraphSearchOptions {
    pub(super) fn apply_path(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        let (path, name) = match args[index].as_str() {
            "--repo-root" | "--source-root" => (&mut self.repo_root, "--repo-root"),
            "--config" => (&mut self.config, "--config"),
            "--db" => (&mut self.db, "--db"),
            "--manifest" => (&mut self.manifest, "--manifest"),
            _ => return Ok(false),
        };
        *path = Some(required_arg(args, index, name)?.into());
        Ok(true)
    }
}
