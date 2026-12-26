use super::*;
impl MaterializeOptions {
    pub(super) fn apply_path(&mut self, args: &[String], index: usize) -> Result<bool, String> {
        let name = args[index].as_str();
        let field = match name {
            "--native-request" => &mut self.input.native_request,
            "--source-root" | "--repo-root" => &mut self.input.source_root,
            "--db" => &mut self.input.db,
            "--manifest" => &mut self.input.manifest,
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
