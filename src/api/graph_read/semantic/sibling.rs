use super::*;

impl File<'_> {
    // Only a unique indexed module with a direct named export is evidence.
    // No filesystem fallback, module execution or recursive re-exports.
    pub(super) fn sibling(&self, i: usize, r: &mut Request) -> Result<Resolution> {
        let Some(entry) = self.relative_import(i) else {
            return Ok(Resolution::missing(Unsupported));
        };
        let (file, index) = self.module_paths(entry.module);
        let path = match (
            r.snapshot.identity(&file).is_ok(),
            r.snapshot.identity(&index).is_ok(),
        ) {
            (true, false) => file,
            (false, true) => index,
            (true, true) => return Ok(Resolution::missing(Ambiguous)),
            _ => return Ok(Resolution::missing(Unresolved)),
        };
        if path == self.path {
            return Ok(Resolution::missing(Unsupported));
        }
        let Some(target) = r.load(&path)? else {
            return Ok(Resolution::missing(Incomplete));
        };
        target.public_function(entry.original, self.language, &mut r.budget)
    }
}
