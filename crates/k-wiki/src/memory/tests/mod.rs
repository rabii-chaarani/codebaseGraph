use super::*;
#[test]
fn only_five_memory_transitions_are_allowed() {
    use MemoryStatus::*;
    let states = [Candidate, Active, Superseded, Quarantined];
    let mut allowed = Vec::new();
    for from in states {
        for to in states {
            if status::allowed(from, to) {
                allowed.push((from, to));
            }
        }
    }
    assert_eq!(
        allowed,
        [
            (Candidate, Active),
            (Candidate, Quarantined),
            (Active, Superseded),
            (Active, Quarantined),
            (Quarantined, Candidate)
        ]
    );
}
