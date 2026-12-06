mod consume;
mod deadline;

use std::{
    marker::PhantomData,
    rc::Rc,
    time::{Duration, Instant},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GrantExhausted {
    Entries,
    Time,
}

/// Cooperative limits. A syscall may exceed the deadline. No grant or authority
/// crosses threads, and no fresh grant may be substituted inside an admission.
pub(crate) struct MutationGrant {
    started: Instant,
    duration: Duration,
    remaining: usize,
    _same_thread: PhantomData<Rc<()>>,
}
impl MutationGrant {
    pub(crate) fn start() -> Self {
        Self::with_limits(100, Duration::from_millis(100))
    }
    #[cfg(test)]
    pub(crate) fn for_test(entries: usize, duration: Duration) -> Self {
        Self::with_limits(entries, duration)
    }
    fn with_limits(entries: usize, duration: Duration) -> Self {
        // All checks measure against the same start, including resumed work
        // within this grant. Neither checking nor consuming entries renews it.
        Self {
            started: Instant::now(),
            duration,
            remaining: entries,
            _same_thread: PhantomData,
        }
    }
}
