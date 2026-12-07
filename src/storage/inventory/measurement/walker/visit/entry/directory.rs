use std::fs::Metadata;

use crate::storage::inventory::physical::{Entry, MAX_DEPTH};
use crate::storage::locks::FileIdentity;

use super::{Role, Walker};

impl Walker<'_> {
    pub(super) fn visit_directory(
        &mut self,
        entry: Entry<'_>,
        metadata: &Metadata,
        identity: FileIdentity,
        root: Role,
        parent: Option<Role>,
        roles: &mut [Option<Role>; MAX_DEPTH],
    ) -> bool {
        let selected = if entry.depth == 0 {
            Some(root)
        } else {
            parent.and_then(|role| self.child_role(role, entry.name))
        };
        let Some(selected) = selected else {
            self.mark_unmeasurable();
            return false;
        };
        if !self.remember(identity) {
            return false;
        }
        roles[entry.depth] = Some(selected);
        let (category, disposition) = self.file_role(selected, b"");
        self.measurement.account(metadata, category, disposition);
        true
    }
}
