use super::OriginPhase;

impl OriginPhase {
    // Decode a validated number into a phase without interpreting other bytes.
    pub(in crate::storage::maintenance::lifecycle::origin::artifact) const ALL: [Self; 4] =
        [Self::Bound, Self::Writing, Self::Complete, Self::Published];

    pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn number(self) -> u8 {
        self as u8
    }

    pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn has_completion(
        self,
    ) -> bool {
        self.number() >= Self::Complete.number()
    }
}
