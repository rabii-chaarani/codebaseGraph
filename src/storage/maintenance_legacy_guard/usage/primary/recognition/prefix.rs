use super::super::super::super::super::locks::FileIdentity;
use super::super::super::super::binding::read;
use std::fs::File;

pub(in crate::storage::maintenance_legacy_guard::usage::primary) fn read_bound_prefix(
    state: &File,
    nonce: [u8; 32],
) -> Option<FileIdentity> {
    read::read(state)
        .ok()
        .filter(|binding| binding.nonce == nonce)
        .map(|binding| binding.gate)
}
