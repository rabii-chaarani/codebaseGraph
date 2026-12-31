use super::*;
// A self-import would re-enter the same snapshot path and cannot prove a target.
impl File<'_> {
    pub(super) fn follow(&self, i: usize, request: &mut Request) -> Result<Resolution> {
        let import = self
            .import(i)
            .ok_or_else(|| NativeError::InvalidInput("invalid import".into()))?;
        let path = match import.path(request.snapshot) {
            Ok(path) if path == self.path => return Ok(Resolution::missing(Unsupported)),
            Ok(path) => path,
            Err(reason) => return Ok(Resolution::missing(reason)),
        };
        let Some(target) = request.load(&path)? else {
            return Ok(Resolution::missing(Incomplete));
        };
        target.export(import.original, &mut request.budget)
    }
}
