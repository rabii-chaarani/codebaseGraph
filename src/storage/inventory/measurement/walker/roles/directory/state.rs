use super::super::super::selection::LocalNames;

use super::Role;

pub(super) fn state_child(names: &LocalNames<'_>, name: &[u8]) -> Option<Role> {
    if name == b".legacy-coverage" {
        Some(Role::Coordination)
    } else if Some(name) == names.storage {
        Some(Role::Managed)
    } else if Some(name) == names.artifacts {
        Some(Role::Artifacts)
    } else {
        match name {
            b"native-staging" | b"snapshots" => Some(Role::Legacy),
            b"direct-runs" => Some(Role::Run),
            _ => None,
        }
    }
}
