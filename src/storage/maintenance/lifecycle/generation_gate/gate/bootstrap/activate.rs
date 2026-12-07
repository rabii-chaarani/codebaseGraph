use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, WriterLease};
use crate::storage::maintenance::lifecycle::ownership::RootCreationAuthority;

use crate::storage::maintenance::lifecycle::generation_gate::gate::binding::GateBinding;
use crate::storage::maintenance::lifecycle::generation_gate::gate::bootstrap::files::FreshGateFiles;
use crate::storage::maintenance::lifecycle::generation_gate::gate::bootstrap::images::Controls;
use crate::storage::maintenance::lifecycle::generation_gate::gate::names::binding::START_BINDING;
mod persist;
mod scope;

pub(super) fn publish(
    created: &mut FreshGateFiles<'_>,
    generations: FileIdentity,
    writer: &WriterLease,
    creation: &RootCreationAuthority<'_>,
    gate: FileIdentity,
    written: Controls,
    nonce: [u8; 32],
) -> Result<(), NativeError> {
    let binding_id = created.create(START_BINDING, b"")?;
    let root = created.root;
    let binding_file = root.open_existing(START_BINDING)?;
    let binding = GateBinding {
        managed: root.identity(),
        generations,
        writer: writer.identity()?,
        gate,
        binding: binding_id,
        data: written.data,
        selector: written.selector,
        parent: scope::parent(creation)?,
        nonce,
    };
    // The binding can be encoded in memory before making it durable.
    persist::write(root, binding_file, &binding.encode())?;
    created.active = true;
    Ok(())
}
