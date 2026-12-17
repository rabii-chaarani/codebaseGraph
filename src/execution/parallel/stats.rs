use super::*;
impl ExecutionPlanStats {
    pub(super) fn record(&mut self, bytes: u64, count: usize, transient: u64) {
        self.high_water_bytes = self
            .high_water_bytes
            .max(bytes.saturating_mul(count as u64).saturating_add(transient));
    }
}
