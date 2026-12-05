mod acquired;
#[cfg(test)]
#[path = "lease/tests/before_lock.rs"]
mod before_lock;
mod binding;
mod contention;
pub(super) mod coordination;
mod fixed;
mod fresh;
mod open;
mod release;

#[cfg(test)]
pub(crate) use self::before_lock::before_lock_test_hook;
pub(crate) use self::contention::is_lock_contended;
pub(crate) use self::fresh::create_new_coordination_in;
pub(crate) use self::open::{
    creating::{open_locked, try_open_locked, try_open_locked_in_existing_parent},
    existing::{
        open_existing_exclusive, open_existing_shared_coordination, try_open_existing_locked,
        try_open_existing_shared_coordination,
    },
    shared::open_shared_coordination,
};

use std::{fs::File, path::PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LockMode {
    Shared,
    Exclusive,
}

#[derive(Debug)]
pub(crate) struct LockedFile {
    path: PathBuf,
    pub(super) file: Option<File>,
    mode: LockMode,
    companions: Vec<LockedFile>,
}

pub(crate) type WriterLease = LockedFile;
pub(crate) type StateLease = LockedFile;
pub(crate) type RunLease = LockedFile;
pub(crate) type RefreshLease = LockedFile;
pub(crate) type WorkerLease = LockedFile;
pub(crate) type CoordinatorLease = LockedFile;
