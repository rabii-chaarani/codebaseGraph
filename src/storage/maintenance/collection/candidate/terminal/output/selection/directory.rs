mod contents;

use crate::storage::maintenance::collection::candidate::absent;
use crate::storage::maintenance::collection::candidate::terminal::output::selection::Search;
use crate::storage::maintenance::collection::candidate::terminal::path::{
    find_workspace_parent, workspace_parent,
};
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;
use std::fs::File;

impl Search<'_, '_> {
    pub(super) fn directory_is_eligible(
        &self,
        receipt: &File,
        fact: &WorkspaceOriginFacts,
    ) -> std::io::Result<bool> {
        let binding = fact.binding;
        let Ok(Some(path)) = find_workspace_parent(
            self.context.root,
            binding.parent,
            self.context.memory,
            self.context.cancel,
        ) else {
            return Ok(false);
        };
        let Ok(parent) = workspace_parent(self.context.root, &path) else {
            return Ok(false);
        };
        let parent = parent.as_ref().unwrap_or(self.context.root);
        match parent.open_directory_readonly(&binding.name[..usize::from(binding.name_len)]) {
            Ok(directory) if directory.identity() == binding.output => {
                self.directory_empty(&directory)
            }
            Err(error) if absent(&error) => Ok(receipt.metadata()?.len() != 1024),
            _ => Ok(false),
        }
    }
}
