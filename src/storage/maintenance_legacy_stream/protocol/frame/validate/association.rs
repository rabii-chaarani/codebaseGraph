use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_association::{LegacyCacheCertificate, LegacyCheckpoint};
use crate::storage::maintenance_legacy_stream::protocol::frame::validate::fixed;

pub(super) fn cache(bytes: &[u8]) -> Result<(), FixedControlError> {
    fixed(bytes, LegacyCacheCertificate::decode)
}

pub(super) fn checkpoint(bytes: &[u8]) -> Result<(), FixedControlError> {
    fixed(bytes, LegacyCheckpoint::decode)
}
