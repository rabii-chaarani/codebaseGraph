use super::*;
use crate::db_writer::GuardedDatabase;
use std::{
    cell::RefCell,
    sync::{Arc, Mutex},
};

mod pool;
pub(crate) use pool::ReadPool;
// Execution workers are synchronous. Restore scope on unwind before admitting
// another operation on this thread, including an exclusive mutation.
thread_local! {static OWNER:RefCell<Option<Arc<ReadPool>>>=const{RefCell::new(None)};}
pub(crate) struct Scope(Option<Arc<ReadPool>>);
impl Drop for Scope {
    fn drop(&mut self) {
        OWNER.replace(self.0.take());
    }
}
pub(crate) fn enter(pool: Arc<ReadPool>) -> Scope {
    Scope(OWNER.replace(Some(pool)))
}
pub(super) fn database(path: &Path) -> Result<Arc<GuardedDatabase>, String> {
    let pool = OWNER.with_borrow(Clone::clone);
    if let Some(pool) = pool {
        return pool.open(path);
    }
    retry_transient_database(READ_RETRY_POLICY, || open_ladybug_database(path, true))
        .map(Arc::new)
        .map_err(|e| e.to_string())
}

pub(super) fn legacy_guard() -> std::sync::MutexGuard<'static, ()> {
    static FTS: Mutex<()> = Mutex::new(());
    FTS.lock().unwrap_or_else(|e| e.into_inner())
}
pub(super) fn isolated(path: &Path) -> Result<Arc<GuardedDatabase>, String> {
    open_ladybug_database_with_config(path, SystemConfig::default().read_only(true))
        .map(Arc::new)
        .map_err(|e| e.to_string())
}
pub(super) fn search_database(path: &Path) -> Result<Arc<GuardedDatabase>, String> {
    match OWNER.with_borrow(Clone::clone) {
        Some(pool) => pool.open(path),
        None => isolated(path),
    }
}
pub(crate) fn coordinated() -> bool {
    OWNER.with_borrow(Option::is_some)
}
pub(crate) mod watch;
