use crate::storage::maintenance::legacy::association::{
    BackupCache, FixedFileStamp, ReplayLegacyCertificates, RootedDirectory,
};
use std::fs::File;

mod access;
mod compare;
mod replay;

pub(super) struct Witnesses<'a> {
    pub(super) database: &'a File,
    pub(super) db_stamp: FixedFileStamp,
    pub(super) manifest: &'a File,
    pub(super) manifest_stamp: FixedFileStamp,
    pub(super) root: &'a RootedDirectory,
    pub(super) backup: Option<BackupCache>,
    pub(super) certificate: [u8; 32],
    pub(super) cache_count: u64,
    pub(super) certificates: &'a dyn ReplayLegacyCertificates,
    pub(super) cancel: &'a dyn Fn() -> bool,
}
