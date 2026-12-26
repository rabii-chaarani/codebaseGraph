use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, BoundConfiguration, CleanupMemory, MaintenanceTarget, PreparedEpoch,
    ReferenceDomain, ReferenceEpoch,
};

use super::{layout, resources};

pub(super) struct Input {
    pub(super) epoch: PreparedEpoch,
    pub(super) binding: BoundConfiguration,
    pub(super) layout: layout::Layout,
    pub(super) resources: resources::Resources,
}

pub(super) fn capture(
    target: &MaintenanceTarget,
    domain: &ReferenceDomain,
    expected: &ReferenceEpoch,
    memory: &CleanupMemory,
) -> Result<Input, AdmissionError> {
    let binding = layout::binding(target, memory)?;
    let mut resources = resources::reserve(target, domain, &binding, memory)?;
    let layout = layout::resolve(&binding, domain)?;
    let epoch = PreparedEpoch::prepare(
        domain,
        expected,
        memory,
        &mut resources.read,
        &mut resources.scratch,
    )?;
    Ok(Input {
        epoch,
        binding,
        layout,
        resources,
    })
}
