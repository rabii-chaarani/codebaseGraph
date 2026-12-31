use super::*;
use binding::name;
// Search from the nearest binding scope. An uncertain inner declaration
// must stop the walk before an outer declaration can be returned.
impl File<'_> {
    pub(super) fn lookup(&self, index: usize, request: &mut Request) -> Result<Resolution> {
        if matches!(self.language, "typescript" | "rust") {
            return self.lexical(index, request);
        }
        if self.unsupported(index) {
            return Ok(Resolution::missing(Unsupported));
        }
        let Some(text) = name(&self.nodes[index]) else {
            return Ok(Resolution::missing(Unsupported));
        };
        for scope in self.scopes(index) {
            match self.scan(scope, text, &mut request.budget)? {
                Err(reason) => return Ok(Resolution::missing(reason)),
                Ok(Some((i, "import"))) => return self.follow(i, request),
                Ok(Some((i, kind))) => return Ok(self.binding(i, kind)),
                Ok(None) => (),
            }
        }
        Ok(Resolution::missing(Unresolved))
    }
}
