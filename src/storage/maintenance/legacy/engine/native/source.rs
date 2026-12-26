use crate::storage::maintenance::legacy::engine::{
    MaintenanceTarget, PreparedTargetBinding, ReferenceDomain, ReferenceEpoch,
};

mod prepare;

pub(super) use prepare::prepare;

pub(super) struct Inputs<'a> {
    pub(super) target: &'a MaintenanceTarget,
    pub(super) binding: &'a PreparedTargetBinding,
    pub(super) domain: &'a ReferenceDomain,
    pub(super) expected: &'a ReferenceEpoch,
}
