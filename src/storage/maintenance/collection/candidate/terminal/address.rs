mod work;

use super::super::{MaintenanceTarget, ReferenceDomain};
use crate::storage::maintenance::{CursorAddress, WorkCategory};

pub(in crate::storage::maintenance::collection::candidate) use work::terminal_work_address;

pub(in crate::storage::maintenance::collection::candidate::terminal) fn terminal_name_address(
    kind: u8,
    name: &[u8],
) -> Option<CursorAddress> {
    if !(1..=127).contains(&name.len()) {
        return None;
    }
    let mut address = [0; 128];
    address[0] = kind;
    address[1..1 + name.len()].copy_from_slice(name);
    Some(CursorAddress(address))
}
pub(in crate::storage::maintenance::collection::candidate::terminal) fn terminal_path_address(
    path: &std::path::Path,
    domain: &ReferenceDomain,
    target: &MaintenanceTarget,
) -> Option<(WorkCategory, CursorAddress)> {
    for kind in 1..=3 {
        let base = domain.workspace_registry(kind, Some(&target.state_root))?;
        if path.parent() == Some(base.as_path()) {
            return Some((
                registry_category(kind),
                terminal_name_address(kind, path.file_name()?.as_encoded_bytes())?,
            ));
        }
    }
    None
}

fn registry_category(kind: u8) -> WorkCategory {
    [WorkCategory::Run, WorkCategory::Run, WorkCategory::Phase][usize::from(kind - 1)]
}
