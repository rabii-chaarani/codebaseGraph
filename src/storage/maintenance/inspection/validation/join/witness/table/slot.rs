use crate::storage::maintenance::inspection::validation::{ValidationIssue, WitnessEvent};

mod seed;

#[derive(Clone, Copy)]
pub(in crate::storage::maintenance::inspection::validation::join::witness) struct WitnessSlot<
    K: Copy,
> {
    pub(in crate::storage::maintenance::inspection::validation::join::witness) key: Option<K>,
    pub(in crate::storage::maintenance::inspection::validation::join::witness) domain: u64,
    pub(in crate::storage::maintenance::inspection::validation::join::witness) hash: [u8; 32],
    pub(in crate::storage::maintenance::inspection::validation::join::witness) native_count: u64,
    pub(in crate::storage::maintenance::inspection::validation::join::witness) expected_count: u64,
    pub(in crate::storage::maintenance::inspection::validation::join::witness) native:
        [Option<K>; 4],
    pub(in crate::storage::maintenance::inspection::validation::join::witness) expected:
        [Option<K>; 4],
    pub(in crate::storage::maintenance::inspection::validation::join::witness) ordinal: [u64; 4],
}
