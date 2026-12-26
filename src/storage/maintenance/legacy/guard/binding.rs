pub(super) mod image;
pub(super) mod read;
mod write;

use super::scope_kind::LegacyScopeKind;
use crate::storage::locks::FileIdentity;

/// The durable binding identifies the source cohort and its two payload names.
/// A decoded binding alone carries no lock custody or producer authorization.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::storage) struct Binding {
    pub(in crate::storage) kind: LegacyScopeKind,
    pub(in crate::storage) root: FileIdentity,
    pub(in crate::storage) gate: FileIdentity,
    pub(in crate::storage) state: FileIdentity,
    pub(in crate::storage) owner: FileIdentity,
    pub(in crate::storage) nonce: [u8; 32],
    pub(in crate::storage) owner_nonce: [u8; 32],
    pub(in crate::storage) key: [u8; 64],
    pub(in crate::storage) database: [u8; 256],
    pub(in crate::storage) database_len: usize,
    pub(in crate::storage) cache: [u8; 256],
    pub(in crate::storage) cache_len: usize,
    pub(in crate::storage) repository: FileIdentity,
}
