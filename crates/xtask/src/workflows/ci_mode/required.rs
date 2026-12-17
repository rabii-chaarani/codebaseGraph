use super::*;
pub(super) fn valid(jobs: &YamlValue) -> bool {
    let required = yaml_path(jobs, &["required"]).unwrap_or(&YamlValue::Null);
    let required_step = yaml_step_by_name(required, "Require current mode and mandatory jobs")
        .unwrap_or(&YamlValue::Null);
    let required_run = yaml_path(required_step, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let required_needs = dependencies();
    let needs = yaml_path(required, &["needs"]).and_then(yaml_string_set);
    needs == Some(required_needs)
        && yaml_path(required, &["if"]).and_then(YamlValue::as_str) == Some("${{ always() }}")
        && yaml_path(required_step, &["env", "RESULTS"]).and_then(YamlValue::as_str)
            == Some("${{ toJSON(needs) }}")
        && yaml_path(required_step, &["env", "DECISION"]).and_then(YamlValue::as_str)
            == Some("${{ needs.classify.outputs.decision }}")
        && yaml_path(required_step, &["env", "GH_TOKEN"]).and_then(YamlValue::as_str)
            == Some("${{ github.token }}")
        && [
            "repository-policy",
            "native_retention",
            "positive_metadata",
            "GITHUB_STEP_SUMMARY",
            "git/ref/heads/main",
            "pulls/$number",
        ]
        .iter()
        .all(|token| required_run.contains(token))
}
fn dependencies() -> BTreeSet<String> {
    BTreeSet::from([
        "classify",
        "fmt",
        "supply-chain",
        "repository-policy",
        "clippy",
        "publish-dry-run",
        "native",
        "native_retention",
    ])
    .into_iter()
    .map(str::to_string)
    .collect::<BTreeSet<_>>()
}
