use super::*;
// Only a lexical function declaration supplies a confirmed endpoint.
// A parameter or assigned callable is a binding, but no target is proven.
impl edges::Walk {
    pub fn visit(
        &mut self,
        r: &mut Request,
        file: &File<'_>,
        i: usize,
        caller: &SyntaxHit,
        level: usize,
    ) -> Result<()> {
        let site = file.site(i);
        let resolution = file.lookup(i + 1, r)?;
        let Some(callee) = resolution.definition else {
            self.issue(site, resolution.reason("unproven_call"));
            return Ok(());
        };
        let target = &r.files[&callee.id.path];
        if target.function(callee.id.ordinal).is_none() {
            self.issue(site, "indirect_call");
            return Ok(());
        }
        self.edge(caller, site, callee, resolution.evidence, level);
        Ok(())
    }
}
impl edges::Walk {
    pub fn proceed(&mut self, request: &mut Request, file: &File<'_>, i: usize) -> Result<bool> {
        check_cancel()?;
        if !request.budget.charge(0) {
            self.issue(file.site(i), "budget");
            return Ok(false);
        }
        if matches!(file.nodes[i].kind, "call" | "call_expression")
            && self.edges.len() + self.issues.len() >= self.limit
        {
            self.issue(file.site(i), "limit");
            return Ok(false);
        }
        Ok(true)
    }
}
