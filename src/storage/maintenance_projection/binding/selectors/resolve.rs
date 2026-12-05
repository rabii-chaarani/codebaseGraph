mod path;
mod repository;

pub(super) use self::repository::verify;

use super::PATH_BYTES;
use crate::storage::{maintenance_budget::CleanupMemory, maintenance_projection::ConfigProjection};
use std::{
    fs::File,
    path::{Path, PathBuf},
};

pub(super) struct ConfigPaths<'a> {
    pub(super) file: &'a File,
    pub(super) projection: &'a ConfigProjection,
    pub(super) config_file: &'a Path,
    pub(super) memory: &'a CleanupMemory,
}
