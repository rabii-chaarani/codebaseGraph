use super::*;

#[test]
fn ignored_paths_are_prefix_matched() {
    let logs = vec![
        "Ignored file: one".into(),
        "Other: Ignored file: two".into(),
        "Ignored file: three".into(),
    ];
    assert_eq!(plan::ignored(&logs), ["one", "three"]);
}
