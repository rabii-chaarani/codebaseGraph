use super::*;
impl SpillMetrics {
    pub(super) fn add_live(&self, bytes: usize) {
        // Keep the saturating update compatible with the Rust 1.82 MSRV;
        // newer toolchains deprecate fetch_update in favor of try_update.
        let mut previous = self.inner.current_bytes.load(AtomicOrdering::Relaxed);
        loop {
            match self.inner.current_bytes.compare_exchange_weak(
                previous,
                previous.saturating_add(bytes),
                AtomicOrdering::Relaxed,
                AtomicOrdering::Relaxed,
            ) {
                Ok(_) => break,
                Err(current) => previous = current,
            }
        }
        self.inner
            .high_water_bytes
            .fetch_max(previous.saturating_add(bytes), AtomicOrdering::Relaxed);
    }

    pub(in crate::staging_writer) fn charge(&self, bytes: usize) -> LiveMemoryCharge {
        self.add_live(bytes);
        LiveMemoryCharge {
            metrics: self.clone(),
            bytes,
        }
    }

    pub(super) fn release_live(&self, bytes: usize) {
        let mut current = self.inner.current_bytes.load(AtomicOrdering::Relaxed);
        while let Err(observed) = self.inner.current_bytes.compare_exchange_weak(
            current,
            current.saturating_sub(bytes),
            AtomicOrdering::Relaxed,
            AtomicOrdering::Relaxed,
        ) {
            current = observed;
        }
    }
}
impl Drop for LiveMemoryCharge {
    fn drop(&mut self) {
        self.metrics.release_live(self.bytes);
    }
}
