use crate::storage::inventory::direct_geometry;

use super::super::super::statistics::{ACTIVE_GRAPH, COORDINATION, UNKNOWN};
use super::super::Walker;
use super::Role;

mod category;
mod coordination;

impl Walker<'_> {
    pub(in crate::storage::inventory::measurement::walker) fn file_role(
        &self,
        role: Role,
        name: &[u8],
    ) -> (usize, usize) {
        if coordination::common(name) {
            return (COORDINATION, 0);
        }
        if matches!(role, Role::State) && self.is_direct_file(name) {
            return (ACTIVE_GRAPH, 0);
        }
        if coordination::for_role(role, name) {
            return (COORDINATION, 0);
        }
        category::for_role(role).unwrap_or((UNKNOWN, 2))
    }

    fn is_direct_file(&self, name: &[u8]) -> bool {
        Some(name) == self.selection.names.manifest
            || self
                .selection
                .names
                .database
                .is_some_and(|base| direct_geometry::matches_bundle_name(base, name))
    }
}
