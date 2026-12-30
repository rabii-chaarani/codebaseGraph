//! Native patterns require verified source even on cache hits.
mod execute;
mod results;
#[cfg(test)]
mod tests;
use crate::{
    error::NativeError,
    parser::tree_sitter::{
        pattern::{Cache, Control, Pattern, QueryCacheStats},
        syntax_grammar,
    },
    scan::confined::Sources,
    storage::syntax::{IndexedFile, SyntaxSnapshot},
};
pub use results::{QueryIssue, SyntaxCapture, SyntaxMatch, SyntaxQueryResults};
use std::{path::Path, sync::atomic::AtomicBool, time::Instant};
type Result<T> = std::result::Result<T, NativeError>;

#[derive(Clone, Copy)]
pub struct SyntaxQuery<'a> {
    /// Canonical grammar selector and trusted compiled grammar fingerprint.
    pub language: &'a str,
    pub fingerprint: [u8; 32],
    pub query: &'a str,
    pub path: Option<&'a str>,
    pub limit: usize,
    pub deadline: Instant,
    pub cancelled: &'a AtomicBool,
}

/// A read-only session bound to one pinned generation and authorized root.
/// Keep the source root stable for this session's lifetime.
pub struct SyntaxQuerySession<'a> {
    snapshot: &'a SyntaxSnapshot,
    sources: Sources,
    cache: Cache,
}
impl<'a> SyntaxQuerySession<'a> {
    pub fn new(snapshot: &'a SyntaxSnapshot, root: &Path, cache_bytes: usize) -> Result<Self> {
        Ok(Self {
            snapshot,
            sources: Sources::open(root)?,
            cache: Cache::new(cache_bytes),
        })
    }
    pub fn cache_stats(&self) -> QueryCacheStats {
        self.cache.stats
    }
    pub fn execute(&mut self, request: SyntaxQuery<'_>) -> Result<SyntaxQueryResults> {
        if !(1..=1000).contains(&request.limit) {
            return Err(NativeError::InvalidInput(
                "native query limit must be 1..1000".into(),
            ));
        }
        let control = Control {
            cancelled: request.cancelled,
            deadline: request.deadline,
        };
        control.check()?;
        let pattern = Pattern::compile(request.language, request.query)?;
        let mut run = execute::Run::new(request, control, pattern);
        for file in self.snapshot.indexed_files() {
            run.visit(self, file)?;
        }
        run.finish(&self.sources)
    }
}
