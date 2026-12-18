use super::{descriptor::build_mcp_descriptor, formats, target, types::McpServerDescriptor};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};
mod clients;
mod config;
mod identity;
mod service;
mod transaction;

#[derive(Default)]
pub(crate) struct Migration {
    pub(crate) root: Option<PathBuf>,
    pub(crate) dry_run: bool,
    pub(crate) extra: Vec<(String, PathBuf)>,
}
struct Change {
    path: PathBuf,
    before: String,
    after: String,
}
fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

impl Migration {
    pub(crate) fn run(
        &self,
        verify: impl FnOnce(&Value) -> Result<(), String>,
    ) -> Result<Value, String> {
        let root = crate::api::context::resolve_repository_root(self.root.as_deref())?;
        let path = root.join(".codebaseGraph/config.json");
        let before = config::read(&path)?;
        let mut payload: Value = serde_json::from_str(&before).map_err(error)?;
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
