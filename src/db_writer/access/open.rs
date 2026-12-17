use super::*;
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
pub fn connect_ladybug_database(database: &Database) -> Result<Connection<'_>, NativeError> {
    Connection::new(database)
        .map_err(|error| NativeError::Database(format!("failed to connect to graph: {error}")))
}
