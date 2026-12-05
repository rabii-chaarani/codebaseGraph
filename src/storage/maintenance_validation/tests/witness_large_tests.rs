use super::*;
struct Large {
    keys: Vec<String>,
    collision: bool,
}
impl ReplayWitnesses for Large {
    type Key = usize;
    fn replay(
        &self,
        _: &CleanupMemory,
        emit: &mut dyn FnMut(WitnessEvent<usize>) -> Result<(), ValidationIssue>,
    ) -> Result<(), ValidationIssue> {
        for id in 4..self.keys.len() {
            for native in [false, true] {
                emit(WitnessEvent {
                    domain: 3,
                    native,
                    ordinal: id as u64,
                    fields: [Some(id), Some(1), Some(1), Some(2), Some(3)],
                })?;
            }
        }
        Ok(())
    }
    fn hash(
        &self,
        key: usize,
        domain: u64,
        _: &CleanupMemory,
    ) -> Result<[u8; 32], ValidationIssue> {
        if self.collision {
            Ok([0; 32])
        } else {
            let mut hash = Sha256::new();
            hash.update(domain.to_le_bytes());
            hash.update(self.keys[key].as_bytes());
            Ok(hash.finalize().into())
        }
    }
    fn compare(&self, a: usize, b: usize, _: &CleanupMemory) -> Result<Ordering, ValidationIssue> {
        Ok(self.keys[a].cmp(&self.keys[b]))
    }
    fn empty(&self, key: usize, _: &CleanupMemory) -> Result<bool, ValidationIssue> {
        Ok(self.keys[key].is_empty())
    }
}
#[test]
fn dc_witness_large_inventory_peak_independent_of_row_count_and_collision_progress() {
    let mut peaks = Vec::new();
    for count in [17, 4097] {
        let mut keys = vec!["".into(), "value".into(), "path".into(), "canonical".into()];
        keys.extend((0..count).map(|i| format!("id-{i:08}")));
        let replay = Large {
            keys,
            collision: false,
        };
        let memory = CleanupMemory::new(100_000).unwrap();
        let before = memory.used();
        let result = join_selected_witnesses(&replay, &memory, 32).unwrap();
        assert!(result.lookup_probes > 0);
        assert_eq!(memory.used(), before);
        peaks.push(memory.peak());
    }
    assert_eq!(peaks[0], peaks[1]);
    let mut keys = vec!["".into(), "value".into(), "path".into(), "canonical".into()];
    keys.extend((0..33).map(|i| format!("id-{i:08}")));
    let replay = Large {
        keys,
        collision: true,
    };
    let memory = CleanupMemory::new(100_000).unwrap();
    let result = join_selected_witnesses(&replay, &memory, 1).unwrap();
    assert_eq!(result.collision_batches, 33);
    assert!(result.passes <= 70);
}
