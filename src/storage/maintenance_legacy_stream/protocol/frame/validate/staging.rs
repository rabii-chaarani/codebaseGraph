mod rows;

use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_legacy_staging::{
    StagingAssociation, StagingPayloadCertificate, StagingProjectionCheckpoint,
};
use crate::storage::maintenance_legacy_stream::protocol::frame::validate::fixed;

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
