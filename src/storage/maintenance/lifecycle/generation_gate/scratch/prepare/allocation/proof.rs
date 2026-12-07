use crate::storage::locks::encode_coordination_incarnation;

use crate::storage::maintenance::lifecycle::generation_gate::gate::state::GateState;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::evidence::RemovalEvidence;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::frames::source::Source;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;
use {
    crate::storage::maintenance::lifecycle::generation_gate::names::resource::resource_name,
    crate::storage::maintenance::lifecycle::generation_gate::names::resource::resource_name_for,
};

/// The pointer must identify a live, uninitialized `RemovalScratch` allocation.
pub(super) unsafe fn initialize(
    pointer: *mut RemovalScratch,
    source: &Source,
    evidence: RemovalEvidence<'_>,
) {
    // SAFETY: the caller supplies an uninitialized allocation of the exact layout.
    unsafe {
        field!(pointer, binding, source.binding.fact);
        field!(
            pointer,
            gate_header,
            encode_coordination_incarnation(source.binding.fact.nonce)
        );
        field!(pointer, source, source.stamps());
        field!(pointer, initial, GateState::Idle);
        field!(pointer, origin_image, evidence.records.origin.encode());
        field!(pointer, final_image, evidence.records.final_record.encode());
        field!(pointer, resource, resource_name());
        field!(pointer, manifest, resource_name_for(b"manifest.json"));
        field!(pointer, removing, GateState::removing(evidence));
    }
}
