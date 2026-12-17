use super::*;
pub(super) fn valid(ci: &YamlValue) -> bool {
    expected(ci, &bases(), &events())
}
fn bases() -> BTreeSet<String> {
    BTreeSet::from([
        "main",
        "cod103-stack/cod-105",
        "cod103-stack/cod-106",
        "cod103-stack/cod-56",
        "cod103-stack/cod-107",
        "cod103-stack/cod-108",
    ])
    .into_iter()
    .map(str::to_string)
    .collect::<BTreeSet<_>>()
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
