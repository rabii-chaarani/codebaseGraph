use super::*;
pub(super) fn valid(preflight: &YamlValue) -> bool {
    let run = yaml_path(preflight, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap_or_default();
    run.contains("[[ \"$SOURCE_SHA\" =~ ^[0-9a-f]{40}$ ]]")
        && run.find("merge-base --is-ancestor \"$SOURCE_SHA\" HEAD")
            .zip(run.find("checkout --detach \"$SOURCE_SHA\""))
            .zip(run.find("cargo run --manifest-path"))
            .is_some_and(|((admit, checkout), cargo)| admit < checkout && checkout < cargo)
&&["cargo run --manifest-path \"$GITHUB_WORKSPACE/workflow-helper/crates/xtask/Cargo.toml\"",
"release-package-preflight --source-dir \"$GITHUB_WORKSPACE/selected-source\"",
"--source-sha \"$SOURCE_SHA\" --tag \"$RELEASE_TAG\"",
"--output \"$report_dir/crate-preflight.json\"",
"report_dir=\"$RUNNER_TEMP/crate-preflight-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT\"",
"artifact-name=crate-preflight-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT",
"run-id=$GITHUB_RUN_ID",
"run-attempt=$GITHUB_RUN_ATTEMPT"].iter().all(|token|run.contains(token))
}
