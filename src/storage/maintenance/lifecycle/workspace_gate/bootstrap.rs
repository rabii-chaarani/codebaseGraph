use crate::error::NativeError;
use crate::storage::layout::root::FreshReferenceRoot;
use crate::storage::locks::{create_new_coordination_in, RootedDirectory, WriterLease};
use crate::storage::maintenance::lifecycle::ownership::RootCreationAuthority;

mod binding;
mod controls;
mod destination;
mod files;

const STARTUP: &[u8] = b".workspace-startup.lock";

/// Publish stable parent controls while the fresh destination and real writer
/// and root exclusions are held.
pub(crate) fn initialize_fresh_workspace_gate(
    fresh: &FreshReferenceRoot,
    writer: &WriterLease,
    creation: &RootCreationAuthority<'_>,
) -> Result<(), NativeError> {
    let destination = destination::open(fresh.path(), fresh.identity(), writer)?;
    let gate_path = fresh.path().join(".workspace-startup.lock");
    let gate = create_new_coordination_in(&destination, STARTUP, &gate_path)?;
    let nonce = creation.incarnation()?;
    gate.initialize_creation_incarnation(nonce)?;
    let root = RootedDirectory::open(creation.root(), creation.root_identity())?;
    let controls = controls::write(&root, nonce)?;
    binding::write(
        &root,
        &destination,
        creation,
        controls,
        || gate.identity(),
        nonce,
    )
}
