mod held;
mod reopened;
mod run;
mod state;

use crate::storage::locks::{FixedLockedFile, RootedDirectory};
use std::path::PathBuf;

pub(super) use run::recover;

pub(super) struct Scope<'a> {
    pub(super) root: &'a RootedDirectory,
    pub(super) gate: &'a FixedLockedFile,
    pub(super) paths: &'a [PathBuf; 3],
}
