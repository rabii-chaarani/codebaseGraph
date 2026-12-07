mod native;

use super::{
    CleanupMemory, MaintenanceTarget, PreparedTargetBinding, ReferenceDomain, ReferenceEpoch,
};

pub(in crate::storage::maintenance::legacy::engine) struct Request<'a> {
    pub(in crate::storage::maintenance::legacy::engine) target: &'a MaintenanceTarget,
    pub(in crate::storage::maintenance::legacy::engine) binding: &'a PreparedTargetBinding,
    pub(in crate::storage::maintenance::legacy::engine) domain: &'a ReferenceDomain,
    pub(in crate::storage::maintenance::legacy::engine) expected: &'a ReferenceEpoch,
    pub(in crate::storage::maintenance::legacy::engine) memory: &'a CleanupMemory,
    pub(in crate::storage::maintenance::legacy::engine) cancel: &'a dyn Fn() -> bool,
}
