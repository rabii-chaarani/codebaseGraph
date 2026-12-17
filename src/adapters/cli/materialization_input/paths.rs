use super::*;
impl MaterializeOptions {
    pub(super) fn apply_path(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        let name = args[index].as_str();
        let field = match name {
            "--native-request" => &mut self.native_request,
            "--source-root" | "--repo-root" => &mut self.source_root,
            "--db" => &mut self.db,
            "--manifest" => &mut self.manifest,
            _ => return Ok(false),
        };
        *field = Some(
            args.get(index + 1)
                .ok_or_else(|| format!("{name} requires a path"))?
                .into(),
        );
        Ok(true)
    }
}
