use std::path::{Path, PathBuf};
use {
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::ADMIN_GATE,
    crate::storage::maintenance::legacy::guard::ADMIN_OWNER,
    crate::storage::maintenance::legacy::guard::ADMIN_STATE,
    crate::storage::maintenance::legacy::guard::GATE,
    crate::storage::maintenance::legacy::guard::OWNER,
    crate::storage::maintenance::legacy::guard::STATE,
};

pub(super) fn paths(root: &Path, kind: LegacyScopeKind) -> [PathBuf; 3] {
    let names = if kind == LegacyScopeKind::ManagedAdministration {
        [ADMIN_GATE, ADMIN_STATE, ADMIN_OWNER]
    } else {
        [GATE, STATE, OWNER]
    };
    names.map(|name| root.join(std::str::from_utf8(name).unwrap()))
}
