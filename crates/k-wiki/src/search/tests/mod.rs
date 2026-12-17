use super::*;
#[test]
fn exact_boost_replaces_prefix_bonus() {
    assert_eq!(ranking::boost("abc", "abc", 10, 4), 10);
    assert_eq!(ranking::boost("abcd", "abc", 10, 4), 4);
    assert_eq!(ranking::boost("zabc", "abc", 10, 4), 0);
}
