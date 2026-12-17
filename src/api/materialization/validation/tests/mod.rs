use super::*;

#[test]
fn physical_counts_require_both_matches() {
    assert!(graph::counts(7, 3, 7, 3).is_ok());
    assert!(graph::counts(7, 3, 7, 2).is_err());
    assert!(graph::counts(7, 3, 6, 3).is_err());
}
