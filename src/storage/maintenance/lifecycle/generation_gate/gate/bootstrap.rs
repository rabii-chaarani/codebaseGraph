use crate::error::NativeError;
use crate::storage::layout::root::FreshReferenceRoot;
use crate::storage::locks::{encode_coordination_incarnation, WriterLease};
use crate::storage::maintenance::lifecycle::ownership::RootCreationAuthority;

use crate::storage::maintenance::lifecycle::generation_gate::gate::names::lock::START_GATE;

mod activate;
mod destination;
mod files;
mod images;

/// Sole genuine fresh-reference-root factory. No ordinary acquisition, old
/// directory, serialized IDs or read-only observation can enroll this protocol.
pub(crate) fn initialize_fresh_generation_gate(
    fresh: &FreshReferenceRoot,
    writer: &WriterLease,
    creation: &RootCreationAuthority<'_>,
) -> Result<(), NativeError> {
    let (root, generations) = destination::open(fresh.path(), fresh.identity(), writer)?;
    let mut nonce = [0; 32];
    getrandom::fill(&mut nonce)
        .map_err(|_| NativeError::InvalidInput("generation_gate_entropy_unavailable".into()))?;
    let mut created = files::FreshGateFiles {
        root: &root,
        files: [None; 5],
        active: false,
    };
    let gate = created.create(START_GATE, &encode_coordination_incarnation(nonce))?;

    let written = images::write(&mut created, nonce)?;
    activate::publish(
        &mut created,
        generations.identity(),
        writer,
        creation,
        gate,
        written,
        nonce,
    )
}
