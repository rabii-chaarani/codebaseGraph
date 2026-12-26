use super::{MaintenanceTarget, Selectors};
use crate::storage::inventory::default_direct;
use std::path::Path;

pub(super) fn for_target(target: &MaintenanceTarget, conventional: &Path) -> Selectors {
    Selectors {
        managed: false,
        storage: conventional.join("storage"),
        direct: default_direct(target),
        stamp: None,
        charge: None,
    }
}
