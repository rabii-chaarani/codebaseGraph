use crate::storage::maintenance::legacy::guard::{
    LegacyScopeKind, ADMIN_GATE, ADMIN_OWNER, ADMIN_STATE, GATE, OWNER, STATE,
};
use std::path::{Path, PathBuf};

pub(super) fn paths(root: &Path, kind: LegacyScopeKind) -> [PathBuf; 3] {
    let names = if kind == LegacyScopeKind::ManagedAdministration {
        [ADMIN_GATE, ADMIN_STATE, ADMIN_OWNER]
    } else {
        [GATE, STATE, OWNER]
    };
    names.map(|name| root.join(std::str::from_utf8(name).unwrap()))
}
