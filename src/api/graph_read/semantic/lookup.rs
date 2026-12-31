use super::*;
use binding::name;
// Search from the nearest binding scope. An uncertain inner declaration
// must stop the walk before an outer declaration can be returned.
impl File<'_> {
    pub(super) fn lookup(
        &self,
        snapshot: &SyntaxSnapshot,
        index: usize,
        budget: &mut Budget,
    ) -> Result<Resolution> {
        if !budget.accepts(&self.nodes)? {
            return Ok(Resolution::missing(Incomplete));
        }
        if self.unsupported(index) {
            return Ok(Resolution::missing(Unsupported));
        }
        let Some(text) = name(&self.nodes[index]) else {
            return Ok(Resolution::missing(Unsupported));
        };
        for scope in self.scopes(index) {
            match self.scan(scope, text, budget)? {
                Err(reason) => return Ok(Resolution::missing(reason)),
                Ok(Some((i, "import"))) => return self.follow(snapshot, i, budget),
                Ok(Some((i, kind))) => return Ok(self.binding(i, kind)),
                Ok(None) => (),
            }
        }
        Ok(Resolution::missing(Unresolved))
    }
}
