use super::super::root::ObservedRoot;
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_bootstrap::{cohort::controls::RootProof, raw_coordination};
use crate::storage::maintenance_legacy_guard::ADMIN_OWNER;

pub(super) fn capture(root: ObservedRoot) -> Result<RootProof, FixedControlError> {
    Ok(RootProof {
        path: root.path,
        binding: root.control.binding,
        gate_header: raw_coordination(&root.gate)?,
        owner_header: raw_coordination(&root.root.open_readonly_file(ADMIN_OWNER)?)?,
        state_stamp: root.control.state_stamp,
        _root_pin: root.root.pin_handle()?,
        state_pin: root.state,
    })
}
