use super::*;
use serde_json::json;
impl Migration {
    pub(crate) fn run(
        &self,
        verify: impl FnOnce(&Value) -> Result<(), String>,
    ) -> Result<Value, String> {
        let (root, path, before, mut payload) = config::load(self)?;
        let Some(http) = payload.pointer("/mcp/http") else {
            return Ok(json!({"action":"unchanged","dry_run":self.dry_run}));
        };
        let legacy = identity::check(&root, &payload, http)?;
        let descriptor = config::descriptor(&root, &path)?;
        let mut edits = self.clients(&descriptor, &legacy.url)?;
        let after = config::render(&mut payload, &descriptor)?;
        edits.push(Change {
            path,
            before,
            after,
        });
        let service = service::inspect(&root, &legacy)?;
        if self.dry_run {
            let paths = edits.iter().map(|c| &c.path).collect::<Vec<_>>();
            return Ok(
                json!({"action":"dry_run","files":paths,"service":service.change().map(|c|&c.path)}),
            );
        }
        verify(&descriptor.as_json())?;
        transaction::commit(&edits, service)
    }
}
