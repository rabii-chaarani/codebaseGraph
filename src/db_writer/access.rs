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

impl RetryPolicy {
    pub const fn new(max_attempts: usize, initial_delay: Duration, max_delay: Duration) -> Self {
        Self {
            max_attempts,
            initial_delay,
            max_delay,
        }
    }
}

pub const READ_RETRY_POLICY: RetryPolicy =
    RetryPolicy::new(3, Duration::from_millis(40), Duration::from_millis(160));
pub const WRITE_RETRY_POLICY: RetryPolicy =
    RetryPolicy::new(8, Duration::from_millis(100), Duration::from_millis(1_000));
const DEFAULT_READ_THREADS: u64 = 2;

pub fn is_transient_database_error(message: &str) -> bool {
    let message = message.to_ascii_lowercase();
    [
        "could not set lock",
        "lock is held",
        "database is locked",
        "database busy",
        "resource busy",
        "couldn't replay shadow pages",
        "read-only mode",
    ]
    .iter()
    .any(|needle| message.contains(needle))
}

pub fn retry_transient_database<T>(
    policy: RetryPolicy,
    mut operation: impl FnMut() -> Result<T, NativeError>,
) -> Result<T, NativeError> {
    let max_attempts = policy.max_attempts.max(1);
    let mut delay = policy.initial_delay;
    for attempt in 1..=max_attempts {
        match operation() {
            Ok(value) => return Ok(value),
            Err(error) => {
                if attempt == max_attempts || !is_transient_database_error(&error.to_string()) {
                    return Err(error);
                }
                thread::sleep(delay);
                delay = delay.saturating_mul(2).min(policy.max_delay);
            }
        }
    }
    unreachable!("retry loop always returns")
}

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

impl Deref for GuardedDatabase {
    type Target = Database;

    fn deref(&self) -> &Self::Target {
        &self.database
    }
}

pub fn open_ladybug_database(
    db_path: &Path,
    read_only: bool,
) -> Result<GuardedDatabase, NativeError> {
    open_ladybug_database_with_threads(db_path, read_only, DEFAULT_READ_THREADS)
}

pub fn open_ladybug_database_with_threads(
    db_path: &Path,
    read_only: bool,
    max_num_threads: u64,
) -> Result<GuardedDatabase, NativeError> {
    let config = SystemConfig::default()
        .read_only(read_only)
        .max_num_threads(max_num_threads);
    open_ladybug_database_with_config(db_path, config)
}

pub(crate) fn open_ladybug_database_with_config(
    db_path: &Path,
    config: SystemConfig,
) -> Result<GuardedDatabase, NativeError> {
    // Acquire before native open, including absent-to-created databases. An
    // open error drops the lease; successful construction moves it with the DB.
    let native_path = guarded_native_path(db_path)?;
    let lease = DatabaseUseLease::acquire_shared(&native_path)?;
    #[cfg(windows)]
    ensure_windows_native_encoding(&native_path)?;
    let database = Database::new(&native_path, config).map_err(|error| {
        NativeError::Database(format!(
            "failed to open graph database {}: {error}",
            db_path.display()
        ))
    })?;
    Ok(GuardedDatabase {
        database,
        _lease: lease,
    })
}

#[cfg(any(windows, test))]
mod encoding;
mod literal;
#[cfg(windows)]
mod native;
#[cfg(windows)]
mod ordinary;
mod path;
#[cfg(windows)]
mod prefix;
#[cfg(windows)]
mod verbatim;
#[cfg(windows)]
use encoding::ensure_windows_native_encoding;
#[cfg(all(test, windows))]
pub(super) use encoding::windows_effective_file_api_code_page;
#[cfg(test)]
pub(super) use encoding::windows_native_encoding_matches;
pub(super) use path::guarded_native_path;
pub fn connect_ladybug_database(database: &Database) -> Result<Connection<'_>, NativeError> {
    Connection::new(database)
        .map_err(|error| NativeError::Database(format!("failed to connect to graph: {error}")))
}

#[cfg(test)]
#[test]
fn literal_rejects_empty_path() {
    assert!(literal::check(Path::new("")).is_err());
}
mod filename;
