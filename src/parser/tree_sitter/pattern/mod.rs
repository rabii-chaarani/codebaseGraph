mod cache;
mod cursor;
mod projection;
#[cfg(test)]
mod tests;
use crate::error::NativeError;
pub(crate) use cache::Cache;
pub use cache::QueryCacheStats;
pub(crate) use cursor::Group;
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};
use tree_sitter::{Language, Query};
type Result<T> = std::result::Result<T, NativeError>;
fn invalid(text: &str) -> NativeError {
    NativeError::InvalidInput(text.into())
}

pub(crate) struct Control<'a> {
    deadline: Instant,
    stopped: std::cell::Cell<bool>,
    cancelled: &'a AtomicBool,
}
impl<'a> Control<'a> {
    pub fn new(deadline: Instant, cancelled: &'a AtomicBool) -> Self {
        Self {
            deadline,
            cancelled,
            stopped: std::cell::Cell::new(false),
        }
    }
    pub fn stopped(&self) -> bool {
        // Native cancellation can look like end-of-stream. Once observed it
        // must survive a caller resetting the shared flag before final checks.
        if self.cancelled.load(Ordering::Relaxed) || Instant::now() >= self.deadline {
            self.stopped.set(true);
        }
        self.stopped.get()
    }
    pub fn check(&self) -> Result<()> {
        if self.stopped() {
            Err(invalid("native query cancelled or deadline elapsed"))
        } else {
            Ok(())
        }
    }
}

pub(crate) struct Pattern {
    language: Language,
    query: Query,
}
impl Pattern {
    pub fn compile(language: &str, text: &str) -> Result<Self> {
        if text.len() > 4096 || text.trim().is_empty() || text.contains('\0') {
            return Err(invalid("invalid query at 1:1 (expected 1..4096 bytes)"));
        }
        let profile = crate::protocol::LanguageProfile {
            language: language.into(),
            grammar_package: String::new(),
            grammar_version: String::new(),
            suffixes: vec![],
            capture_mappings: vec![],
            root_node_types: vec![],
        };
        let (_, language) = super::syntax_grammar(&profile)?;
        let query = Query::new(&language, text).map_err(|e| invalid(&e.to_string()))?;
        validate(&query, text)?;
        Ok(Self { language, query })
    }
}
fn validate(query: &Query, text: &str) -> Result<()> {
    if query.pattern_count() == 0 {
        return Err(invalid("no native pattern at 1:1"));
    }
    for i in 0..query.pattern_count() {
        if !query.general_predicates(i).is_empty()
            || !query.property_predicates(i).is_empty()
            || !query.property_settings(i).is_empty()
        {
            let prefix = &text[..query.start_byte_for_pattern(i)];
            let row = prefix.bytes().filter(|&c| c == b'\n').count() + 1;
            let col = prefix.rsplit('\n').next().unwrap_or("").len() + 1;
            return Err(invalid(&format!(
                "unsupported predicate or directive in pattern at {row}:{col}"
            )));
        }
    }
    Ok(())
}
