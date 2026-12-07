mod match_hash;

use super::Hash;

mod next;

/// Depth-first traversal over the bits of a full digest. Branches split only
/// after a replay observes distinct exact hashes beyond the table capacity.
#[derive(Default)]
pub(in super::super) struct Prefix {
    bytes: Hash,
    bits: usize,
}
