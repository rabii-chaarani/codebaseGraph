mod binding;
mod transitions;

use super::{OriginFacts, OriginScope};
use crate::storage::locks::FileIdentity;

/// The physical receipt stays bound to the same root scope, key and directory
/// for the entire append-only history. Payload authority depends on the caller.
pub(super) struct ReceiptBinding {
    pub(super) scope: OriginScope,
    pub(super) key: [u8; 32],
    pub(super) directory: FileIdentity,
    pub(super) receipt: FileIdentity,
}
