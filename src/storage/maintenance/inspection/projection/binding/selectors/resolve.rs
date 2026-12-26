mod path;
mod repository;

pub(super) use self::repository::verify;

use super::PATH_BYTES;
use std::{
    fs::File,
    path::{Path, PathBuf},
};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::inspection::projection::ConfigProjection,
};

pub(super) struct ConfigPaths<'a> {
    pub(super) file: &'a File,
    pub(super) projection: &'a ConfigProjection,
    pub(super) config_file: &'a Path,
    pub(super) memory: &'a CleanupMemory,
}
