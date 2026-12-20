use super::*;
#[derive(Clone, Copy)]
struct Key(&'static str);
struct Replay {
    rows: Vec<WitnessEvent<Key>>,
    collision: bool,
}
impl ReplayWitnesses for Replay {
    type Key = Key;
    fn replay(
        &self,
        _: &CleanupMemory,
        emit: &mut dyn FnMut(WitnessEvent<Key>) -> Result<(), ValidationIssue>,
    ) -> Result<(), ValidationIssue> {
        for row in &self.rows {
            emit(*row)?;
        }
        Ok(())
    }
    fn hash(&self, key: Key, domain: u64, _: &CleanupMemory) -> Result<[u8; 32], ValidationIssue> {
        Ok(witness_hash(self.collision, domain, || key.0))
    }
    fn compare(
        &self,
        left: Key,
        right: Key,
        _: &CleanupMemory,
    ) -> Result<Ordering, ValidationIssue> {
        Ok(left.0.cmp(right.0))
    }
    fn empty(&self, key: Key, _: &CleanupMemory) -> Result<bool, ValidationIssue> {
        Ok(key.0.is_empty())
    }
}
fn row(id: &'static str, native: bool, ordinal: u64, value: &'static str) -> WitnessEvent<Key> {
    WitnessEvent {
        domain: 0,
        native,
        ordinal,
        fields: [
            Some(Key(id)),
            Some(Key(value)),
            Some(Key("kind")),
            Some(Key("path")),
            Some(Key("canonical")),
        ],
    }
}
#[test]
fn dc_witness_first_nonempty_all_ids_multiplicity_and_capacity_one_collisions() {
    for collision in [false, true] {
        for capacity in [1, 2, 10] {
            let memory = CleanupMemory::new(100_000).unwrap();
            let floor = memory.used();
            let replay = Replay {
                collision,
                rows: vec![
                    row("b", false, 0, ""),
                    row("a", true, 0, "first"),
                    row("b", true, 0, "first"),
                    row("b", false, 2, "later"),
                    row("a", false, 1, "first"),
                    row("b", false, 1, "first"),
                ],
            };
            let facts = join_selected_witnesses(&replay, &memory, capacity).unwrap();
            assert!(facts.passes >= 1);
            assert_eq!(memory.used(), floor);
            let mut bad = replay;
            bad.rows.push(row("extra", true, 0, "first"));
            assert_eq!(
                join_selected_witnesses(&bad, &memory, capacity).unwrap_err(),
                ValidationIssue::RawRowsDiffer
            );
            bad.rows.pop();
            bad.rows.push(row("extra", false, 0, "first"));
            assert_eq!(
                join_selected_witnesses(&bad, &memory, capacity).unwrap_err(),
                ValidationIssue::RawRowsDiffer
            );
            bad.rows.pop();
            bad.rows.push(row("a", true, 0, "first"));
            assert_eq!(
                join_selected_witnesses(&bad, &memory, capacity).unwrap_err(),
                ValidationIssue::RawRowsDiffer
            );
        }
    }
}
#[test]
fn dc_witness_each_field_chooses_first_nonempty_and_allocation_failure() {
    let memory = CleanupMemory::new(100_000).unwrap();
    let mut first = row("id", false, 0, "");
    first.fields[2] = Some(Key(""));
    let second = row("id", false, 1, "value");
    let native = row("id", true, 0, "value");
    let replay = Replay {
        rows: vec![first, second, native],
        collision: true,
    };
    assert!(join_selected_witnesses(&replay, &memory, 1).is_ok());
    assert!(join_selected_witnesses(&replay, &memory, 0).is_err());
    let small = CleanupMemory::new(64).unwrap();
    assert!(join_selected_witnesses(&replay, &small, 1).is_err());
    assert_eq!(small.used(), CleanupMemory::new(64).unwrap().used());
}

pub(super) fn witness_hash<'a>(
    collision: bool,
    domain: u64,
    key: impl FnOnce() -> &'a str,
) -> [u8; 32] {
    if collision {
        [0; 32]
    } else {
        let mut hash = Sha256::new();
        hash.update(domain.to_le_bytes());
        hash.update(key().as_bytes());
        hash.finalize().into()
    }
}
