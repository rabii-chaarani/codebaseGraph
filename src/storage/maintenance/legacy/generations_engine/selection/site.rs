use std::path::PathBuf;

pub(super) mod direct;
pub(super) mod managed;
mod paths;

pub(super) use paths::generation;

pub(super) struct Site {
    pub(super) storage: PathBuf,
    pub(super) member: PathBuf,
    pub(super) artifact: PathBuf,
}
