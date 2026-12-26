use crate::storage::locks::{
    FileIdentity, FixedControlError, FixedControlScratch, RootedDirectory,
};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;

use super::{gate, transport, Authority};

pub(in crate::storage::maintenance::lifecycle::workspace_gate::prepare) fn observe(
    domain: &ReferenceDomain,
    reference: (FileIdentity, FileIdentity, [u8; 32], FileIdentity),
    scratch: &mut FixedControlScratch,
    memory: &CleanupMemory,
) -> Result<Authority, FixedControlError> {
    let parent_root = domain.artifact_root().to_owned();
    let parent_controls = RootedDirectory::open_readonly_root(&parent_root, reference.0)?;
    let gate = domain.workspace_startup_path();
    let (gate_file, gate_stamp) = gate::observe(&gate, reference.2, scratch)?;
    let transport = transport::boxed(&parent_controls, reference, gate_stamp.identity(), memory)?;
    Ok(Authority {
        parent_root,
        _parent_controls: parent_controls,
        gate,
        _gate_file: gate_file,
        gate_stamp,
        transport,
    })
}
