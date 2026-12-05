use crate::storage::inventory::MaintenanceTarget;

use super::super::walker::{roles::Role, Walker};
use super::direct;

mod managed;
use crate::storage::inventory::physical::root as open;

impl Walker<'_> {
    pub(in crate::storage::inventory::measurement) fn observe_references(
        &mut self,
        target: &MaintenanceTarget,
    ) {
        if let Some(storage) = &target.storage_root {
            if let Ok(root) = open(storage) {
                self.observe_managed_references(root, storage);
            }
        } else if let Some(pair) = &target.direct_pair {
            direct::observe_references(self, &pair.manifest);
        }
    }

    pub(in crate::storage::inventory::measurement) fn observe_roots(
        &mut self,
        target: &MaintenanceTarget,
    ) {
        let state = &target.state_root;
        if open(state)
            .and_then(|root| self.walk(root, Role::State, state))
            .is_err()
        {
            self.mark_unmeasurable();
        }
        if let Some(storage) = &target.storage_root {
            if open(storage)
                .and_then(|root| self.walk(root, Role::Managed, storage))
                .is_err()
            {
                self.mark_unmeasurable();
            }
        }
    }
}
