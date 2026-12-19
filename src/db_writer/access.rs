use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease;
use lbug::{Connection, Database, SystemConfig};
use std::{
    ops::Deref,
    path::{Component, Path, PathBuf},
    thread,
    time::Duration,
};

#[derive(Clone, Copy, Debug)]
pub struct RetryPolicy {
    max_attempts: usize,
    initial_delay: Duration,
    max_delay: Duration,
}

pub const READ_RETRY_POLICY: RetryPolicy =
    RetryPolicy::new(3, Duration::from_millis(40), Duration::from_millis(160));
pub const WRITE_RETRY_POLICY: RetryPolicy =
    RetryPolicy::new(8, Duration::from_millis(100), Duration::from_millis(1_000));
const DEFAULT_READ_THREADS: u64 = 2;

mod open;
mod retry;
pub(crate) use open::open_ladybug_database_with_config;
pub use open::{
    connect_ladybug_database, open_ladybug_database, open_ladybug_database_with_threads,
};
pub use retry::{is_transient_database_error, retry_transient_database};
/// A native database and its physical-resource exclusion, owned together.
///
/// Connections borrow the native handle through this wrapper, so safe Rust
/// cannot release the exclusion while a connection remains in use.
///
/// ```no_run
/// use codebase_graph::db_writer::{connect_ladybug_database, open_ladybug_database};
/// let database = open_ladybug_database(std::path::Path::new("graph.lbug"), true)?;
/// let connection = connect_ladybug_database(&database)?;
/// connection.query("RETURN 1")?;
/// drop(connection);
/// drop(database);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// ```compile_fail
/// use codebase_graph::db_writer::{connect_ladybug_database, open_ladybug_database};
/// let database = open_ladybug_database(std::path::Path::new("graph.lbug"), true).unwrap();
/// let connection = connect_ladybug_database(&database).unwrap();
/// drop(database);
/// connection.query("RETURN 1").unwrap();
/// ```
///
/// ```compile_fail
/// use codebase_graph::db_writer::open_ladybug_database;
/// let database = open_ladybug_database(std::path::Path::new("graph.lbug"), true).unwrap();
/// let native: lbug::Database = *database;
/// ```
#[derive(Debug)]
pub struct GuardedDatabase {
    // Rust drops fields in declaration order: close the native database before
    // releasing either family or resource exclusion, including during unwind.
    database: Database,
    _lease: DatabaseUseLease,
}

#[cfg(any(windows, test))]
mod encoding;
mod literal;
#[cfg(windows)]
mod native;
#[cfg(not(windows))]
#[path = "access/portable.rs"]
mod native;
#[cfg(windows)]
mod ordinary;
mod path;
#[cfg(windows)]
mod prefix;
#[cfg(windows)]
mod verbatim;
#[cfg(all(test, windows))]
pub(super) use encoding::windows_effective_file_api_code_page;
#[cfg(test)]
pub(super) use encoding::windows_native_encoding_matches;
pub(super) use path::guarded_native_path;
#[cfg(test)]
#[test]
fn literal_rejects_empty_path() {
    assert!(literal::check(Path::new("")).is_err());
}
mod filename;

#[cfg(test)]
#[test]
fn retry_recognizes_case_insensitive_busy() {
    assert!(retry::is_transient_database_error("DATABASE BUSY"));
}
