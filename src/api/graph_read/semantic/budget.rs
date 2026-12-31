//! Cooperative request limits. Account for retained decoded nodes and labels
//! independently of the existing codec limits on transient decoding work.
//! An exhausted budget cannot become available again.
use super::*;
use std::time::{Duration, Instant};

pub(super) struct Budget {
    pub(super) deadline: Instant,
    left: Option<usize>,
}

pub(super) fn check_cancel() -> Result<()> {
    crate::api::cancel::check().map_err(NativeError::InvalidInput)
}

impl Budget {
    pub(super) fn new() -> Self {
        Self {
            deadline: Instant::now() + Duration::from_millis(500),
            left: Some(32 << 20),
        }
    }

    pub(super) fn charge(&mut self, bytes: usize) -> bool {
        // checked_sub keeps an exhaustion distinct from exactly zero remaining.
        // A zero-byte checkpoint also enforces the wall-clock deadline.
        self.left = self.left.and_then(|n| n.checked_sub(bytes));
        self.left.is_some() && Instant::now() < self.deadline
    }

    pub(super) fn accepts(&mut self, nodes: &[NamedNode]) -> Result<bool> {
        if !self.charge(std::mem::size_of_val(nodes)) {
            return Ok(false);
        }
        // Chunked checks bound cancellation latency on a large file without
        // performing a clock read on every identifier.
        for chunk in nodes.chunks(256) {
            check_cancel()?;
            let labels = chunk.iter().filter_map(|n| n.preview.as_ref());
            if !self.charge(labels.map(String::capacity).sum()) {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
