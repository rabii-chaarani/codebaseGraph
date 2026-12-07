mod state;

use super::Hash;

/// A full replay classifies the exact hashes even when the table overflows.
pub(in super::super) struct Bucket {
    pub(in super::super) overflow: bool,
    pub(in super::super) first: Option<Hash>,
    diverse: bool,
}
