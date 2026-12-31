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
        let owner = file
            .ancestors(i)
            .take_while(|&p| file.nodes[p].kind != "function_declaration")
            .find(|&p| file.is_body(p));
        let Some(name) = owner
            .and_then(|p| file.nodes[p].parent)
            .and_then(|f| file.function_name(f))
        else {
            self.walk.issue(site, "unproven_caller");
            return Ok(());
        };
        let result = file.lookup(name, r)?;
        if let Some(caller) = result.definition {
            self.walk.edges.push(json!({"caller":caller,"site":site,"callee":hit,"depth":level,"evidence":"direct_call"}));
            self.walk.enqueue(caller, level + 1);
        } else {
            self.walk.issue(site, "unproven_caller");
        }
        Ok(())
    }
}
