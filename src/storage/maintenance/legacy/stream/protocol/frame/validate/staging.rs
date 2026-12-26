mod rows;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::stream::protocol::frame::validate::fixed;
use {
    crate::storage::maintenance::legacy::staging::StagingAssociation,
    crate::storage::maintenance::legacy::staging::StagingPayloadCertificate,
    crate::storage::maintenance::legacy::staging::StagingProjectionCheckpoint,
};

pub(super) use rows::rows;

pub(super) fn payload(bytes: &[u8]) -> Result<(), FixedControlError> {
    fixed(bytes, StagingPayloadCertificate::decode)
}

pub(super) fn checkpoint(bytes: &[u8]) -> Result<(), FixedControlError> {
    fixed(bytes, StagingProjectionCheckpoint::decode)
}

pub(super) fn seal(bytes: &[u8]) -> Result<(), FixedControlError> {
    fixed(bytes, StagingAssociation::decode)
}
