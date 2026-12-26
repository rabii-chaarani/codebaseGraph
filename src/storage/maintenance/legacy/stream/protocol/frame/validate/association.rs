use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::stream::protocol::frame::validate::fixed;
use {
    crate::storage::maintenance::legacy::association::LegacyCacheCertificate,
    crate::storage::maintenance::legacy::association::LegacyCheckpoint,
};

pub(super) fn cache(bytes: &[u8]) -> Result<(), FixedControlError> {
    fixed(bytes, LegacyCacheCertificate::decode)
}

pub(super) fn checkpoint(bytes: &[u8]) -> Result<(), FixedControlError> {
    fixed(bytes, LegacyCheckpoint::decode)
}
