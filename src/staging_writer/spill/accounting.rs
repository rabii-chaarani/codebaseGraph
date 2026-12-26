use super::*;
impl SpillMetrics {
    pub(super) fn add_written(&self, bytes: u64) {
        let mut current = self.inner.bytes_written.load(AtomicOrdering::Relaxed);
        while let Err(observed) = self.inner.bytes_written.compare_exchange_weak(
            current,
            current.saturating_add(bytes),
            AtomicOrdering::Relaxed,
            AtomicOrdering::Relaxed,
        ) {
            current = observed;
        }
    }

    pub(in crate::staging_writer) fn snapshot(&self) -> (u64, usize) {
        (
            self.inner.bytes_written.load(AtomicOrdering::Relaxed),
            self.inner.high_water_bytes.load(AtomicOrdering::Relaxed),
        )
    }

    #[cfg(test)]
    pub(super) fn current_bytes(&self) -> usize {
        self.inner.current_bytes.load(AtomicOrdering::Relaxed)
    }
}

pub(super) fn record_written(metrics: &SpillMetrics, length: u32) {
    metrics.add_written(LENGTH_PREFIX_BYTES as u64 + u64::from(length));
}
