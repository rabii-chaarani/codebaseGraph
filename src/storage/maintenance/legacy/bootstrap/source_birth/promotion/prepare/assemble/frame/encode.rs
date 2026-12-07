mod slot;

use super::{Binding, FixedControlError, StateImage};
use {
    crate::storage::maintenance::legacy::guard::LegacyScopeKind,
    crate::storage::maintenance::legacy::guard::Record,
    crate::storage::maintenance::legacy::guard::BINDING_BYTES,
    crate::storage::maintenance::legacy::guard::STATE_BYTES,
};

pub(super) fn image(
    binding: &Binding,
    mut record: Record,
) -> Result<StateImage, FixedControlError> {
    if binding.kind == LegacyScopeKind::NativeStaging {
        record.root_use = binding.gate;
    }
    let mut image = [0; STATE_BYTES as usize];
    image[..BINDING_BYTES].copy_from_slice(&binding.encode());
    slot::initial(&mut image, &binding.nonce, &record)?;
    Ok(image)
}
