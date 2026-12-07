use {
    crate::storage::maintenance::lifecycle::generation_gate::scratch::GateState,
    crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch,
};

impl RemovalScratch {
    pub(in crate::storage::maintenance::lifecycle::generation_gate) fn initial_is_idle(
        &self,
    ) -> bool {
        self.initial == GateState::Idle
    }

    pub(in crate::storage::maintenance::lifecycle::generation_gate) fn matches_removal(
        &self,
        evidence: crate::storage::maintenance::lifecycle::generation_gate::receipts::evidence::RemovalEvidence<
            '_,
        >,
    ) -> bool {
        self.removing == GateState::removing(evidence)
    }

    /// Advisory observation only: no retirement/removal capability is minted.
    pub(crate) fn observed_committed_idle(&self) -> bool {
        self.initial_is_idle() && self.recovery_end == 0
    }
    #[cfg(test)]
    pub(crate) fn fail_after_transport_step(&mut self, step: usize) {
        self.fail_after = Some(step);
    }
}
