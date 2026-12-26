use super::super::triggers::bases;
use super::*;
pub(super) fn valid(ci: &YamlValue) -> bool {
    expected(ci, &bases(), &events())
}
fn events() -> BTreeSet<String> {
    BTreeSet::from([
        "opened",
        "synchronize",
        "reopened",
        "edited",
        "labeled",
        "unlabeled",
    ])
    .into_iter()
    .map(str::to_string)
    .collect::<BTreeSet<_>>()
}
fn expected(
    ci: &YamlValue,
    expected_bases: &BTreeSet<String>,
    expected_events: &BTreeSet<String>,
) -> bool {
    !(!yaml_matches_string_set(
        yaml_path(ci, &["on", "pull_request", "branches"]),
        expected_bases,
    ) || !yaml_matches_string_set(
        yaml_path(ci, &["on", "pull_request", "types"]),
        expected_events,
    ) || !yaml_matches_string_set(
        yaml_path(ci, &["on", "push", "branches"]),
        &BTreeSet::from(["main".to_string()]),
    ) || yaml_mapping_key_set(yaml_path(ci, &["on"]))
        != Some(BTreeSet::from([
            "pull_request".to_string(),
            "push".to_string(),
        ])))
}
