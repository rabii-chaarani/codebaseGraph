use super::*;
// A self-import would re-enter the same snapshot path and cannot prove a target.
impl File<'_> {
    pub(super) fn follow(
        &self,
        snapshot: &SyntaxSnapshot,
        i: usize,
        budget: &mut Budget,
    ) -> Result<Resolution> {
        let import = self
            .import(i)
            .ok_or_else(|| NativeError::InvalidInput("invalid import".into()))?;
        let path = match import.path(snapshot) {
            Ok(path) if path == self.path => return Ok(Resolution::missing(Unsupported)),
            Ok(path) => path,
            Err(reason) => return Ok(Resolution::missing(reason)),
        };
        check_cancel()?;
        let target = File::open(snapshot, &path)?;
        let mut result = target.export(import.original, budget)?;
        result.files_examined = 2;
        Ok(result)
    }
}
