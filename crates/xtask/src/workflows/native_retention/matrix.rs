use super::*;
pub(super) fn valid(native_job: &YamlValue) -> bool {
    yaml_path(native_job, &["strategy", "matrix", "include"])
        .and_then(YamlValue::as_sequence)
        .is_some_and(|targets| {
            let expected_targets: BTreeSet<String> = NATIVE_TARGETS
                .iter()
                .map(|target| target.as_str().to_string())
                .collect();
            let actual_targets: BTreeSet<String> = targets
                .iter()
                .filter_map(|target| {
                    yaml_path(target, &["target"])
                        .and_then(YamlValue::as_str)
                        .map(str::to_string)
                })
                .collect();
            targets.len() == expected_targets.len()
                && actual_targets == expected_targets
                && targets.iter().all(|target| {
                    yaml_path(target, &["run-tests"]).and_then(YamlValue::as_bool) == Some(true)
                })
        })
}
