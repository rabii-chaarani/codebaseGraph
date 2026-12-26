mod access;
mod profile;

use super::super::super::super::StagingProfile;
use crate::storage::locks::{FileIdentity, FixedFileStamp};

pub(super) struct Address {
    pub(super) profile: StagingProfile,
    pub(super) name: [u8; 255],
    pub(super) name_len: u8,
    pub(super) parent: FileIdentity,
    pub(super) stamp: FixedFileStamp,
}
