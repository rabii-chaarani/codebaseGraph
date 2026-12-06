use crate::error::NativeError;
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::generation_gate::gate::bootstrap::files::FreshGateFiles;

mod selector;
mod slots;

pub(super) struct Controls {
    pub(super) data: [FileIdentity; 2],
    pub(super) selector: FileIdentity,
}

pub(super) fn write(
    created: &mut FreshGateFiles<'_>,
    nonce: [u8; 32],
) -> Result<Controls, NativeError> {
    let (data, slot_digest) = slots::create(created, &nonce)?;
    let selector = selector::create(created, &nonce, slot_digest)?;
    Ok(Controls { data, selector })
}
