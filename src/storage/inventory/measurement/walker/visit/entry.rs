use std::fs::Metadata;

use crate::storage::inventory::physical::{Entry, Problem, MAX_DEPTH};

use crate::storage::locks::FileIdentity;

use super::super::table::{identity, Lookup};
use super::{Role, Walker};

mod directory;

impl Walker<'_> {
    pub(super) fn visit_entry(
        &mut self,
        entry: Entry<'_>,
        root: Role,
        roles: &mut [Option<Role>; MAX_DEPTH],
    ) -> Result<bool, Problem> {
        let (Some(metadata), Some(identity)) = (entry.metadata, entry.identity) else {
            self.mark_unmeasurable();
            return Ok(false);
        };
        let parent = entry
            .depth
            .checked_sub(1)
            .map_or(Some(root), |index| roles[index]);
        if metadata.is_dir() {
            return Ok(self.visit_directory(entry, metadata, identity, root, parent, roles));
        }
        if metadata.is_file() {
            self.visit_file(entry, metadata, identity, parent)?;
        } else {
            self.mark_unmeasurable();
        }
        Ok(false)
    }

    fn visit_file(
        &mut self,
        entry: Entry<'_>,
        metadata: &Metadata,
        identity: FileIdentity,
        parent: Option<Role>,
    ) -> Result<(), Problem> {
        if self.remember(identity) {
            let (category, disposition) = self.file_role(parent.ok_or(Problem::Limit)?, entry.name);
            self.measurement.account(metadata, category, disposition);
        }
        Ok(())
    }

    pub(super) fn remember(&mut self, file: FileIdentity) -> bool {
        let result = identity::record(&mut self.ids, file);
        if matches!(result, Lookup::Full) {
            self.mark_unmeasurable();
            self.measurement.resource_limited = true;
        }
        matches!(result, Lookup::Vacant)
    }
}
