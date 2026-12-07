mod access;

use super::RootedDirectory;

pub(in crate::storage::maintenance::collection::candidate::advance::leaf) struct Opened {
    pub(super) key: [u8; 64],
    pub(super) prefix: Option<RootedDirectory>,
    pub(in crate::storage::maintenance::collection::candidate::advance::leaf) directory:
        RootedDirectory,
}
