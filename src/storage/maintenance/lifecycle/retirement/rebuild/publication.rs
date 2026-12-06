mod capture;
mod record;
mod verify;

use crate::storage::locks::{FileIdentity, RootedDirectory};

pub(super) struct Publication {
    pub(super) anchor: RootedDirectory,
    database: FileIdentity,
    manifest: FileIdentity,
}

pub(super) use self::capture::capture;
