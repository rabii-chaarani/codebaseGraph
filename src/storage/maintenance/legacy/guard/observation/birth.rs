use super::super::{
    binding::image::BINDING_BYTES, binding::Binding, capsule::read_creation_capsule,
};
use sha2::{Digest, Sha256};
use std::fs::File;
use {
    crate::storage::locks::created_file_nonce, crate::storage::locks::FixedControlError,
    crate::storage::locks::FixedControlProblem, crate::storage::locks::RootedDirectory,
};

pub(super) fn require_committed(
    root: &RootedDirectory,
    state: &File,
    binding: &Binding,
    wire: &[u8; BINDING_BYTES],
) -> Result<(), FixedControlError> {
    let Some(capsule) = read_creation_capsule(root, state)? else {
        return Ok(());
    };
    if !same_template(&capsule.template, binding) {
        return Err(FixedControlError::Invalid(FixedControlProblem::Changed));
    }
    let mut hash = Sha256::new();
    hash.update(b"CGLegacySourceBirthCommitted01");
    hash.update(capsule.permission.job);
    hash.update(wire);
    let nonce: [u8; 32] = hash.finalize().into();
    if created_file_nonce(state)? != Some(nonce) {
        return Err(FixedControlError::Invalid(FixedControlProblem::Busy));
    }
    Ok(())
}

fn same_template(template: &Binding, binding: &Binding) -> bool {
    (
        template.kind,
        template.repository,
        template.key,
        template.database_len,
        template.cache_len,
        template.database,
        template.cache,
    ) == (
        binding.kind,
        binding.repository,
        binding.key,
        binding.database_len,
        binding.cache_len,
        binding.database,
        binding.cache,
    )
}
