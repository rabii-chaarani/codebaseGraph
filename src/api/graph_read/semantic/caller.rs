use super::*;
use reverse::Reverse;
use serde_json::json;
impl Reverse<'_> {
    // A call in a function header is evaluated outside that function's body.
    // Never assign such a site to that function based on ancestry alone.
    pub fn caller(
        &mut self,
        r: &mut Request,
        file: &File<'_>,
        i: usize,
        hit: &SyntaxHit,
        level: usize,
    ) -> Result<()> {
        let site = file.site(file.nodes[i].parent.unwrap());
        let owner = file.ancestors(i).find(|&p| {
            file.nodes[p].field == Some("body") && file.parent_kind(p) == "function_definition"
        });
        let Some(owner) = owner else {
            self.walk.issue(site, "no_function_owner");
            return Ok(());
        };
        let f = file.nodes[owner].parent.unwrap();
        let result = file.lookup(f + 1, r)?;
        if let Some(caller) = result.definition {
            self.walk.edges.push(json!({"caller":caller,"site":site,"callee":hit,"depth":level,"evidence":"direct_call"}));
            self.walk.enqueue(caller, level + 1);
        } else {
            self.walk.issue(site, "unproven_caller");
        }
        Ok(())
    }
}
