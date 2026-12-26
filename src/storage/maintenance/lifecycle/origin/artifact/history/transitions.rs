use super::OriginFacts;

impl OriginFacts {
    pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn same_operation(
        &self,
        old: Self,
    ) -> bool {
        Self {
            phase: old.phase,
            byte_len: old.byte_len,
            payload_sha256: old.payload_sha256,
            payload_stamp: old.payload_stamp,
            ..*self
        } == old
    }

    pub(in crate::storage::maintenance::lifecycle::origin::artifact) fn same_completed_payload(
        &self,
        other: Self,
    ) -> bool {
        self.byte_len == other.byte_len && self.payload_sha256 == other.payload_sha256
    }
}
