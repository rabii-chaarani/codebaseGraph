use super::{ValidationIssue, WitnessEvent, WitnessSlot};

impl<K: Copy> WitnessSlot<K> {
    pub(in crate::storage::maintenance::inspection::validation::join::witness) fn empty() -> Self {
        Self {
            key: None,
            domain: 0,
            hash: [0; 32],
            native_count: 0,
            expected_count: 0,
            native: [None; 4],
            expected: [None; 4],
            ordinal: [u64::MAX; 4],
        }
    }

    pub(in crate::storage::maintenance::inspection::validation::join::witness) fn key(
        event: WitnessEvent<K>,
        hash: [u8; 32],
    ) -> Result<Self, ValidationIssue> {
        let key = event.fields[0].ok_or(ValidationIssue::Schema)?;
        Ok(Self {
            key: Some(key),
            domain: event.domain,
            hash,
            ..Self::empty()
        })
    }

    pub(in crate::storage::maintenance::inspection::validation::join::witness) fn address(
        &self,
    ) -> (u64, K) {
        (self.domain, self.key.unwrap())
    }
}
