use super::*;
impl ReadPool {
    pub(in crate::api::graph_read) fn open(
        &self,
        path: &Path,
    ) -> Result<Arc<GuardedDatabase>, String> {
        let mut handle = self.handle.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(db) = handle
            .as_ref()
            .filter(|(key, _)| key == path)
            .and_then(|(_, weak)| weak.upgrade())
        {
            return Ok(db);
        }
        let db = retry_transient_database(READ_RETRY_POLICY, || {
            open_ladybug_database_with_threads(path, true, self.threads.max(1))
        })
        .map_err(|e| e.to_string())?;
        let db = Arc::new(db);
        *handle = Some((path.to_owned(), Arc::downgrade(&db)));
        Ok(db)
    }
}
impl ReadPool {
    pub(crate) fn new(threads: u64) -> Self {
        Self {
            threads,
            ..Default::default()
        }
    }
    pub(crate) fn live(&self) -> usize {
        self.handle
            .try_lock()
            .ok()
            .and_then(|h| h.as_ref().map(|(_, w)| usize::from(w.strong_count() > 0)))
            .unwrap_or(0)
    }
}
