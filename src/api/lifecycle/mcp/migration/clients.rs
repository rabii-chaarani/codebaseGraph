use super::super::types::McpServerDescriptor;
use super::super::{formats, target};
use super::*;
use std::collections::BTreeMap;
impl Migration {
    pub(super) fn clients(
        &self,
        d: &McpServerDescriptor,
        url: &str,
    ) -> Result<Vec<Change>, String> {
        let paths = self.paths(d)?;
        let mut edits = Vec::new();
        for (path, adapter) in paths {
            if let Some(change) = prepare(path, &adapter, d, url)? {
                edits.push(change)
            }
        }
        Ok(edits)
    }
}
mod registration;
use registration::prepare;
mod paths;
