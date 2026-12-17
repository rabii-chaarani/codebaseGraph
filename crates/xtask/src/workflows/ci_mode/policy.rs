use super::*;
pub(super) fn valid(ci: &YamlValue, jobs: &YamlValue) -> bool {
    let policy = yaml_path(jobs, &["repository-policy"]).unwrap_or(&YamlValue::Null);
    let policy_steps = yaml_path(policy, &["steps"]).and_then(YamlValue::as_sequence);
    let policy_runs: Vec<&str> = policy_steps
        .into_iter()
        .flatten()
        .filter_map(|step| yaml_path(step, &["run"]).and_then(YamlValue::as_str))
        .collect();
    let publication_job = yaml_path(jobs, &["publish-dry-run"]).unwrap_or(&YamlValue::Null);
    let policy_gate = yaml_step_by_name(policy, "Check repository release policy")
        .and_then(|step| yaml_path(step, &["run"]))
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    let release_gate_steps = count_gates(policy_steps);
    ci_repository_policy_valid(ci)
        && release_gate_steps == 1
        && policy_runs.len() == 3
        && policy_runs
            .iter()
            .filter(|run| **run == "cargo test -p xtask --locked")
            .count()
            == 1
        && policy_gate.contains("args=(release-gate --source-sha")
        && !yaml_contains_string(
            publication_job,
            "cargo run -p xtask --locked -- release-gate",
        )
}
fn count_gates(policy_steps: Option<&Vec<YamlValue>>) -> usize {
    policy_steps
        .into_iter()
        .flatten()
        .filter(|step| {
            yaml_path(step, &["name"]).and_then(YamlValue::as_str)
                == Some("Check repository release policy")
                && yaml_path(step, &["run"])
                    .and_then(YamlValue::as_str)
                    .is_some_and(|run| run.contains("args=(release-gate --source-sha"))
        })
        .count()
}
