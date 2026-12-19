use super::*;
use crate::db_writer::open_ladybug_database_with_threads;
use std::{path::PathBuf, sync::Weak};
/// Owner-local index of currently borrowed databases. Never pin an idle
/// generation or keep a Direct database open beyond its read lease.
#[derive(Debug, Default)]
pub(crate) struct ReadPool {
    handle: Mutex<Option<(PathBuf, Weak<GuardedDatabase>)>>,
    threads: u64,
}
mod open;
