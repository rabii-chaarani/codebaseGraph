use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};
mod clients;
mod config;
mod identity;
mod service;
mod transaction;

#[derive(Default)]
pub(crate) struct Migration {
    pub(crate) root: Option<PathBuf>,
    pub(crate) dry_run: bool,
    pub(crate) extra: Vec<(String, PathBuf)>,
}
struct Change {
    path: PathBuf,
    before: String,
    after: String,
}
fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

mod run;
