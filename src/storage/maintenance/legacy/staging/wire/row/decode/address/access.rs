use super::super::super::super::super::StagingIssue;
use super::super::super::super::identity::get_id;
use super::super::super::STAGING_ROW_BYTES;
use super::{profile, Address};
use crate::storage::locks::FixedFileStamp;

impl Address {
    pub(in crate::storage::maintenance::legacy::staging::wire::row::decode) fn decode(
        bytes: &[u8; STAGING_ROW_BYTES],
    ) -> Result<Self, StagingIssue> {
        let profile = profile::decode(bytes)?;
        let stamp = FixedFileStamp::decode_checkpoint((&bytes[304..384]).try_into().unwrap())
            .map_err(|_| StagingIssue::Changed)?;
        Ok(Self {
            profile,
            name: bytes[32..287].try_into().unwrap(),
            name_len: bytes[12],
            parent: get_id(&bytes[288..304]),
            stamp,
        })
    }
}
