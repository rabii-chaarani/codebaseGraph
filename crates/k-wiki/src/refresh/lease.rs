use super::*;
impl RefreshCoordinator {
    pub fn start_next(
        &mut self,
        dependencies: &BTreeMap<String, BundleDependencyIndex>,
    ) -> Option<RefreshLease> {
        if self.active_sequence.is_some() || self.pending.is_empty() {
            return None;
        }

        self.next_sequence += 1;
        let sequence = self.next_sequence;
        self.active_sequence = Some(sequence);

        let pending = std::mem::take(&mut self.pending);
        let bundles = planning::plans(pending, dependencies);
        Some(RefreshLease { sequence, bundles })
    }

    pub fn complete(&mut self, sequence: u64, completion: RefreshCompletion) -> bool {
        if self.active_sequence != Some(sequence) {
            return false;
        }

        self.active_sequence = None;
        match completion {
            RefreshCompletion::Success => self.last_failure.clear(),
            RefreshCompletion::Failure { diagnostics } => self.last_failure = diagnostics,
        }
        true
    }
}
