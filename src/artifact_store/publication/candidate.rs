use super::*;

pub(super) struct Candidate<'a> {
    pub(super) root_path: &'a Path,
    pub(super) root: &'a RootedDirectory,
    pub(super) prefix: &'a RootedDirectory,
    pub(super) key: &'a str,
    pub(super) temp: &'a RootedDirectory,
    pub(super) payload_identity: crate::storage::locks::FileIdentity,
    pub(super) accepted: (u64, [u8; 32]),
}
