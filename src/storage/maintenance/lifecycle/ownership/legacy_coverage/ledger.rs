use crate::storage::locks::FixedControlProblem as Problem;
mod codec;
pub(super) mod identity;

use super::COUNT;
use crate::storage::locks::FileIdentity;

#[derive(Clone, Copy)]
pub(super) struct Ledger {
    pub(super) binding: identity::LedgerBinding,
    pub(super) operation: [u8; 32],
    pub(super) index: usize,
    pub(super) ids: [FileIdentity; COUNT],
}
