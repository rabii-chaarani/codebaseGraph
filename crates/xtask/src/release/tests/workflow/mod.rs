//! Execute the actual workflow Bash with a closed, local GitHub API fixture.
use serde_json::{json, Value};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    process::{Command, Output},
};

const SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const MAIN: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const NEXT_MAIN: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
const TAG_OBJECT: &str = "cccccccccccccccccccccccccccccccccccccccc";
const NEW_TAG_OBJECT: &str = "dddddddddddddddddddddddddddddddddddddddd";

#[derive(Debug)]
struct ProcessCall {
    program: String,
    cwd: String,
    args: Vec<String>,
}

struct PreflightFailure {
    name: &'static str,
    report: Option<Value>,
    overrides: Vec<(&'static str, &'static str)>,
}

fn valid_preflight_report() -> Value {
    json!({
        "schema_version": 1,
        "source_sha": SHA,
        "version": "2.0.0",
        "tag_name": "v2.0.0",
        "verification": "publish-dry-run",
        "crate_bytes": 1,
        "crate_sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    })
}

fn preflight_failures() -> Vec<PreflightFailure> {
    let valid = valid_preflight_report();
    let mut cases = vec![
        PreflightFailure {
            name: "failed result",
            report: Some(valid.clone()),
            overrides: vec![("PREFLIGHT_RESULT", "failure")],
        },
        PreflightFailure {
            name: "cancelled result",
            report: Some(valid.clone()),
            overrides: vec![("PREFLIGHT_RESULT", "cancelled")],
        },
        PreflightFailure {
            name: "missing result",
            report: Some(valid.clone()),
            overrides: vec![("PREFLIGHT_RESULT", "")],
        },
        PreflightFailure {
            name: "unexpected skipped result",
            report: Some(valid.clone()),
            overrides: vec![("PREFLIGHT_RESULT", "skipped")],
        },
        PreflightFailure {
            name: "missing report",
            report: None,
            overrides: vec![],
        },
        PreflightFailure {
            name: "wrong source environment",
            report: Some(valid.clone()),
            overrides: vec![("SOURCE_SHA", MAIN)],
        },
        PreflightFailure {
            name: "wrong version environment",
            report: Some(valid.clone()),
            overrides: vec![("RELEASE_VERSION", "2.0.1")],
        },
        PreflightFailure {
            name: "wrong tag environment",
            report: Some(valid.clone()),
            overrides: vec![("RELEASE_TAG", "v2.0.1")],
        },
        PreflightFailure {
            name: "wrong producer run",
            report: Some(valid.clone()),
            overrides: vec![("PREFLIGHT_RUN_ID", "41")],
        },
        PreflightFailure {
            name: "missing producer attempt",
            report: Some(valid.clone()),
            overrides: vec![("PREFLIGHT_ATTEMPT", "")],
        },
        PreflightFailure {
            name: "zero producer attempt",
            report: Some(valid.clone()),
            overrides: vec![("PREFLIGHT_ATTEMPT", "0")],
        },
        PreflightFailure {
            name: "future producer attempt",
            report: Some(valid.clone()),
            overrides: vec![("PREFLIGHT_ATTEMPT", "4")],
        },
        PreflightFailure {
            name: "invalid current attempt",
            report: Some(valid.clone()),
            overrides: vec![("GITHUB_RUN_ATTEMPT", "0")],
        },
        PreflightFailure {
            name: "wrong artifact attempt",
            report: Some(valid.clone()),
            overrides: vec![("PREFLIGHT_ARTIFACT", "crate-preflight-42-2")],
        },
        PreflightFailure {
            name: "wrong artifact run",
            report: Some(valid.clone()),
            overrides: vec![("PREFLIGHT_ARTIFACT", "crate-preflight-41-3")],
        },
    ];
    for (name, field, value) in [
        ("wrong source report", "source_sha", json!(MAIN)),
        ("wrong version report", "version", json!("2.0.1")),
        ("wrong tag report", "tag_name", json!("v2.0.1")),
        ("wrong schema", "schema_version", json!(2)),
        ("wrong verification", "verification", json!("package")),
        ("zero package size", "crate_bytes", json!(0)),
        ("oversize package", "crate_bytes", json!(10_485_761)),
        ("fractional package size", "crate_bytes", json!(1.5)),
        ("string package size", "crate_bytes", json!("1")),
        (
            "uppercase digest",
            "crate_sha256",
            json!("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"),
        ),
        (
            "short digest",
            "crate_sha256",
            json!("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        ),
    ] {
        let mut report = valid.clone();
        report[field] = value;
        cases.push(PreflightFailure {
            name,
            report: Some(report),
            overrides: vec![],
        });
    }
    cases
}

fn process_calls(path: &PathBuf) -> Vec<ProcessCall> {
    let bytes = fs::read(path).unwrap_or_default();
    let values = bytes
        .split(|byte| *byte == 0)
        .filter(|value| !value.is_empty())
        .map(|value| String::from_utf8(value.to_vec()).unwrap())
        .collect::<Vec<_>>();
    let mut calls = Vec::new();
    let mut index = 0;
    while index < values.len() {
        let program = values[index].clone();
        let cwd = values[index + 1].clone();
        let count = values[index + 2].parse::<usize>().unwrap();
        index += 3;
        let end = index + count;
        assert!(end <= values.len(), "truncated subprocess call log");
        calls.push(ProcessCall {
            program,
            cwd,
            args: values[index..end].to_vec(),
        });
        index = end;
    }
    calls
}

struct Fixture {
    root: PathBuf,
    run: Value,
    pulls: Value,
}

impl Fixture {
    fn new() -> Self {
        let root = fs::canonicalize(crate::unique_temp_dir("release_workflow").unwrap()).unwrap();
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::create_dir_all(root.join("dist/metadata")).unwrap();
        fs::create_dir_all(root.join("dist/release-assets")).unwrap();
        fs::create_dir_all(root.join("assets")).unwrap();
        fs::create_dir_all(root.join("workflow-helper/crates/xtask")).unwrap();
        fs::create_dir_all(root.join("selected-source")).unwrap();
        fs::write(root.join("calls"), "").unwrap();
        fs::write(root.join("process-calls"), "").unwrap();
        fs::write(root.join("curl-reads"), "0").unwrap();
        for target in crate::NATIVE_TARGETS {
            let archive = target.archive_name("2.0.0");
            fs::write(
                root.join("dist/release-assets").join(&archive),
                b"validated archive",
            )
            .unwrap();
            fs::write(
                root.join("dist/release-assets")
                    .join(format!("{archive}.sha256")),
                b"validated sidecar",
            )
            .unwrap();
        }
        fs::write(
            root.join("bin/gh"),
            r##"#!/bin/bash
set -euo pipefail
printf '%s\0%s\0%s\0' "gh" "$PWD" "$#" >> "$RUNNER_TEMP/process-calls"
printf '%s\0' "$@" >> "$RUNNER_TEMP/process-calls"
echo "$*" >> "$RUNNER_TEMP/calls"
release_file="$RUNNER_TEMP/release"
assets="$RUNNER_TEMP/assets"
case "$*" in
  *"actions/runs/42") printf '%s' "$MOCK_RUN" ;;
  "api repos/owner/repo/git/ref/heads/main --jq .object.sha")
    [[ "$MOCK_MAIN_FAIL" != true ]] || { echo 'main lookup failed' >&2; exit 98; }
    printf '%s' "$MOCK_MAIN" ;;
  "api repos/owner/repo/compare/$MOCK_COMPARE_SOURCE...$MOCK_MAIN --jq .status")
    [[ "$MOCK_COMPARE_FAIL" != true ]] || { echo 'comparison failed' >&2; exit 98; }
    printf '%s' "$MOCK_COMPARISON" ;;
  *"/commits/"*"/pulls?per_page=100") printf '%s' "$MOCK_PULLS" ;;
  *"contents/.release-please-manifest.json?"*) printf 'eyIuIjoiMi4wLjAifQ==' ;;
  *"actions/workflows/ci.yml/runs?"*) printf '%s' "$MOCK_PROPOSAL_RUNS" ;;
  *"pulls?state=closed"*) printf '%s' "$MOCK_PENDING_PULLS" ;;
  *"--method POST"*"git/refs"*)
    [[ "$*" == *"sha=$SOURCE_SHA"* ]] || exit 96
    jq -n --arg sha "$SOURCE_SHA" '{object:{type:"commit",sha:$sha}}' > "$RUNNER_TEMP/ref"
    cat "$RUNNER_TEMP/ref" ;;
  "api repos/owner/repo/git/ref/tags/$MOCK_TAG_NAME")
    tag_reads=0
    [[ ! -f "$RUNNER_TEMP/tag-reads" ]] || tag_reads="$(cat "$RUNNER_TEMP/tag-reads")"
    tag_reads=$((tag_reads + 1))
    printf '%s' "$tag_reads" > "$RUNNER_TEMP/tag-reads"
    if [[ "$MOCK_TAG_FAIL" == true || ( "$MOCK_TAG_FAIL_AFTER" != 0 && "$tag_reads" -ge "$MOCK_TAG_FAIL_AFTER" ) ]]; then
      printf '{"status":"503"}'
      exit 1
    fi
    if [[ -e "$RUNNER_TEMP/ref" ]]; then
      if [[ "$MOCK_TAG_CHANGE_AFTER" != 0 && "$tag_reads" -ge "$MOCK_TAG_CHANGE_AFTER" ]]; then
        if [[ "$MOCK_FINAL_REF" == 'null' ]]; then printf '{"status":"404"}'; exit 1; fi
        printf '%s' "$MOCK_FINAL_REF"
      else
        cat "$RUNNER_TEMP/ref"
      fi
    elif [[ "$MOCK_REF" != 'null' ]]; then printf '%s' "$MOCK_REF"
    else printf '{"status":"404"}'; exit 1; fi ;;
  "api repos/owner/repo/git/tags/$MOCK_ANNOTATED_OBJECT --jq .object.sha")
    [[ "$MOCK_ANNOTATION_FAIL" != true ]] || { echo 'annotation lookup failed' >&2; exit 98; }
    printf '%s' "$MOCK_ANNOTATED_TARGET" ;;
  "api repos/owner/repo/git/tags/$MOCK_FINAL_ANNOTATED_OBJECT --jq .object.sha")
    [[ "$MOCK_ANNOTATION_FAIL" != true ]] || { echo 'annotation lookup failed' >&2; exit 98; }
    printf '%s' "$MOCK_FINAL_ANNOTATED_TARGET" ;;
  *"--method POST"*"/releases --input "*)
    [[ ! -e "$release_file" ]] || { echo 'Duplicate release' >&2; exit 95; }
    cp "${!#}" "$RUNNER_TEMP/request"
    jq --argjson freeze "$MOCK_FREEZE" '. + {id:7,immutable:((.draft | not) and $freeze)}' "$RUNNER_TEMP/request" > "$release_file"
    [[ "$MOCK_LOST_CREATE" != true ]] || exit 92
    cat "$release_file" ;;
  *"--method PATCH"*"/releases/7 --input "*)
    [[ "$(jq -r .immutable "$release_file")" != true ]] || exit 94
    cp "${!#}" "$RUNNER_TEMP/publish-request"
    jq --slurpfile patch "$RUNNER_TEMP/publish-request" --argjson freeze "$MOCK_FREEZE" '. + $patch[0] | .immutable = ((.draft | not) and $freeze)' "$release_file" > "$RUNNER_TEMP/updated"
    mv "$RUNNER_TEMP/updated" "$release_file"
    [[ "$MOCK_LOST_PUBLISH" != true ]] || exit 91
    cat "$release_file" ;;
  *"releases/tags/v2.0.0")
    # The real tag endpoint does not establish whether a draft exists.
    if [[ -e "$release_file" && "$(jq -r .draft "$release_file")" == false ]]; then cat "$release_file"
    else printf '{"status":"404"}'; exit 1; fi ;;
  *"releases/7/assets?per_page=100")
    for asset in "$assets"/*; do
      [[ -f "$asset" ]] || continue
      jq -n --arg name "$(basename "$asset")" --argjson size "$(wc -c < "$asset")" '{id:$name,name:$name,size:$size}'
    done | jq -s '[.]' ;;
  *"releases/assets/"*)
    name="${!#}"
    name="${name##*/}"
    cat "$assets/$name" ;;
  *"releases/7") cat "$release_file" ;;
  *"releases?per_page=100")
    # Separate pages exercise authenticated paginated draft discovery.
    pages="$MOCK_RELEASES"
    if [[ -e "$RUNNER_TEMP/uploaded" ]]; then pages="$(jq --argjson late "$MOCK_LATE_RELEASES" '. + $late' <<<"$pages")"; fi
    jq --slurpfile release <(if [[ -e "$release_file" ]]; then cat "$release_file"; fi) '. + [$release]' <<<"$pages" ;;
  "pr edit 124 --repo owner/repo --add-label autorelease: tagged --remove-label autorelease: pending") touch "$RUNNER_TEMP/finalized" ;;
  "release upload "*)
    [[ "$(jq -r .immutable "$release_file")" != true ]] || { echo 'Immutable release rejects asset upload' >&2; exit 93; }
    [[ "$MOCK_UPLOAD_FAIL" != true ]] || exit 90
    shift 3
    for file in "$@"; do
      [[ "$file" != --* ]] || break
      cp "$file" "$assets/$(basename "$file")"
    done
    touch "$RUNNER_TEMP/uploaded"
    if [[ -n "$MOCK_CORRUPT" ]]; then printf 'invalidated bytes' > "$assets/$MOCK_CORRUPT"; fi ;;
  *) echo "Unexpected GitHub request: $*" >&2; exit 97 ;;
esac
"##,
        )
        .unwrap();
        fs::write(
            root.join("bin/cargo"),
            r##"#!/bin/bash
set -euo pipefail
printf '%s\0%s\0%s\0' "cargo" "$PWD" "$#" >> "$RUNNER_TEMP/process-calls"
printf '%s\0' "$@" >> "$RUNNER_TEMP/process-calls"
case "${1:-}" in
  run)
    [[ "$#" -eq 14 && "$PWD" == "$GITHUB_WORKSPACE" &&
       "$1" == run && "$2" == --manifest-path &&
       "$3" == "$GITHUB_WORKSPACE/workflow-helper/crates/xtask/Cargo.toml" &&
       "$4" == --locked && "$5" == -- && "$6" == release-package-preflight &&
       "$7" == --source-dir && "$8" == "$GITHUB_WORKSPACE/selected-source" &&
       "$9" == --source-sha && "${10}" == "$SOURCE_SHA" &&
       "${11}" == --tag && "${12}" == "$RELEASE_TAG" &&
       "${13}" == --output &&
       "${14}" == "$RUNNER_TEMP/crate-preflight-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT/crate-preflight.json" ]] || {
      echo "Unexpected crate preflight invocation: $*" >&2
      exit 96
    }
    if [[ "${REAL_PREFLIGHT_GIT:-false}" == true ]]; then
      [[ "$("$REAL_GIT" -C "$GITHUB_WORKSPACE/selected-source" rev-parse HEAD)" == "$SOURCE_SHA" ]] || exit 98
    fi
    case "$MOCK_PREFLIGHT_FAILURE" in
      dry-run) echo 'mock cargo dry-run failed' >&2; exit 41 ;;
      size) echo 'mock exact-size check failed' >&2; exit 42 ;;
      none) ;;
      *) echo "Unexpected preflight failure mode: $MOCK_PREFLIGHT_FAILURE" >&2; exit 97 ;;
    esac
    printf '{"schema_version":1,"source_sha":"%s","version":"2.0.0","tag_name":"%s","verification":"publish-dry-run","crate_bytes":1,"crate_sha256":"%064d"}\n'       "$SOURCE_SHA" "$RELEASE_TAG" 0 > "${14}"
    ;;
  publish)
    [[ "$#" -eq 2 && "$1" == publish && "$2" == --locked && "$PWD" == "$GITHUB_WORKSPACE" ]] || {
      echo "Unexpected Cargo publish invocation: $*" >&2
      exit 96
    }
    status="$MOCK_CARGO_PUBLISH_STATUS"
    [[ "$status" =~ ^[0-9]+$ ]] || { echo 'Invalid mock Cargo status' >&2; exit 97; }
    exit "$status"
    ;;
  *) echo "Unexpected Cargo invocation: $*" >&2; exit 97 ;;
esac
"##,
        )
        .unwrap();
        fs::write(
            root.join("bin/curl"),
            r##"#!/bin/bash
set -euo pipefail
printf '%s\0%s\0%s\0' "curl" "$PWD" "$#" >> "$RUNNER_TEMP/process-calls"
printf '%s\0' "$@" >> "$RUNNER_TEMP/process-calls"
[[ "$#" -eq 10 && "$1" == --fail && "$2" == --silent && "$3" == --show-error &&
   "$4" == --connect-timeout && "$5" == 10 && "$6" == --max-time && "$7" == 30 &&
   "$8" == --user-agent &&
   "$9" == "codebaseGraph-release-workflow ($GITHUB_SERVER_URL/$GITHUB_REPOSITORY)" &&
   "${10}" == "https://crates.io/api/v1/crates/$CRATE_NAME/$CRATE_VERSION" ]] || {
  echo "Unexpected crates.io query: $*" >&2
  exit 96
}
count="$(cat "$RUNNER_TEMP/curl-reads")"
count=$((count + 1))
printf '%s' "$count" > "$RUNNER_TEMP/curl-reads"
case "$MOCK_CURL_MODE" in
  present) exit 0 ;;
  absent) exit 22 ;;
  lost) if [[ "$count" == 1 ]]; then exit 22; else exit 0; fi ;;
  *) echo "Unexpected curl mode: $MOCK_CURL_MODE" >&2; exit 97 ;;
esac
"##,
        )
        .unwrap();
        fs::write(
            root.join("bin/git"),
            r##"#!/bin/bash
set -euo pipefail
printf '%s\0%s\0%s\0' "git" "$PWD" "$#" >> "$RUNNER_TEMP/process-calls"
printf '%s\0' "$@" >> "$RUNNER_TEMP/process-calls"
if [[ "$#" -ge 3 && "$1" == -C && "$2" == "$GITHUB_WORKSPACE/selected-source" ]]; then
  if [[ "$#" -eq 6 && "$3" == merge-base && "$4" == --is-ancestor && "$5" == "$SOURCE_SHA" && "$6" == HEAD ]] ||
     [[ "$#" -eq 5 && "$3" == checkout && "$4" == --detach && "$5" == "$SOURCE_SHA" ]]; then
    [[ "${MOCK_GIT_ERROR:-false}" != true ]] || exit 73
    if [[ "${REAL_PREFLIGHT_GIT:-false}" == true ]]; then exec "$REAL_GIT" "$@"; fi
    exit 0
  fi
fi
[[ "$#" -eq 2 && "$1" == rev-parse && "$2" == HEAD ]] || {
  echo "Unexpected Git invocation: $*" >&2
  exit 96
}
printf '%s\n' "$MOCK_GIT_HEAD"
"##,
        )
        .unwrap();
        fs::write(
            root.join("bin/sleep"),
            r##"#!/bin/bash
set -euo pipefail
printf '%s\0%s\0%s\0' "sleep" "$PWD" "$#" >> "$RUNNER_TEMP/process-calls"
printf '%s\0' "$@" >> "$RUNNER_TEMP/process-calls"
[[ "$#" -eq 1 ]] || { echo "Unexpected sleep invocation: $*" >&2; exit 96; }
case "$1" in 15|30|45) exit 0 ;; *) echo "Unexpected sleep duration: $1" >&2; exit 97 ;; esac
"##,
        )
        .unwrap();
        for executable in ["gh", "cargo", "curl", "git", "sleep"] {
            fs::set_permissions(
                root.join("bin").join(executable),
                fs::Permissions::from_mode(0o755),
            )
            .unwrap();
        }
        fs::write(root.join("dist/metadata/release-metadata.json"), json!({
            "source_sha":SHA,"tag_name":"v2.0.0","version":"2.0.0","notes":"## 2.0.0\nVerified notes, not $(touch injected)."
        }).to_string()).unwrap();
        Self {
            root,
            run: json!({"id":42,"repository":{"full_name":"owner/repo"},"path":".github/workflows/ci.yml","event":"push","head_branch":"main","status":"completed","conclusion":"success","head_sha":SHA}),
            pulls: json!([[{
                "number":124,"merged_at":"2026-09-23","merge_commit_sha":SHA,
                "base":{"ref":"main","repo":{"full_name":"owner/repo"}},
                "head":{"ref":"release-please--branches--main--components--codebase-graph","repo":{"full_name":"owner/repo"}},
                "labels":[{"name":"autorelease: pending"}]
            }]]),
        }
    }

    fn execute(&self, script: &str, overrides: &[(&str, &str)]) -> Output {
        fs::write(self.root.join("output"), "").unwrap();
        let path = format!(
            "{}:{}",
            self.root.join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut command = Command::new("bash");
        command
            .args(["-c", script])
            .current_dir(&self.root)
            .env_clear()
            .envs([
                ("PATH", path),
                ("REAL_GIT", real_git().display().to_string()),
                ("GITHUB_REPOSITORY", "owner/repo".into()),
                ("GITHUB_SERVER_URL", "https://github.com".into()),
                ("GITHUB_WORKSPACE", self.root.display().to_string()),
                ("GITHUB_RUN_ID", "42".into()),
                ("GITHUB_RUN_ATTEMPT", "3".into()),
                ("CI_RUN_ID", "42".into()),
                ("EXPECTED_SHA", SHA.into()),
                ("REQUIRE_RELEASE", "true".into()),
                ("MOCK_RUN", self.run.to_string()),
                ("MOCK_PULLS", self.pulls.to_string()),
                ("MOCK_MAIN", MAIN.into()),
                ("MOCK_COMPARISON", "ahead".into()),
                ("MOCK_MAIN_FAIL", "false".into()),
                ("MOCK_COMPARE_FAIL", "false".into()),
                ("MOCK_COMPARE_SOURCE", SHA.into()),
                ("MOCK_REF", "null".into()),
                ("MOCK_TAG_NAME", "v2.0.0".into()),
                ("MOCK_TAG_FAIL", "false".into()),
                ("MOCK_TAG_FAIL_AFTER", "0".into()),
                ("MOCK_TAG_CHANGE_AFTER", "0".into()),
                (
                    "MOCK_FINAL_REF",
                    json!({"object":{"type":"commit","sha":SHA}}).to_string(),
                ),
                ("MOCK_ANNOTATION_FAIL", "false".into()),
                ("MOCK_ANNOTATED_OBJECT", TAG_OBJECT.into()),
                ("MOCK_ANNOTATED_TARGET", SHA.into()),
                ("MOCK_FINAL_ANNOTATED_OBJECT", NEW_TAG_OBJECT.into()),
                ("MOCK_FINAL_ANNOTATED_TARGET", MAIN.into()),
                ("MOCK_RELEASES", "[]".into()),
                ("AUTOMATIC", "true".into()),
                ("MOCK_FREEZE", "true".into()),
                ("MOCK_UPLOAD_FAIL", "false".into()),
                ("MOCK_CORRUPT", "".into()),
                ("MOCK_LOST_CREATE", "false".into()),
                ("MOCK_LOST_PUBLISH", "false".into()),
                ("MOCK_LATE_RELEASES", "[]".into()),
                ("MOCK_PENDING_PULLS", self.pulls.to_string()),
                (
                    "MOCK_PROPOSAL_RUNS",
                    json!([{"workflow_runs":[{"path":".github/workflows/ci.yml","head_sha":MAIN,"head_branch":"main","event":"push","status":"completed","conclusion":"success"}]}]).to_string(),
                ),
                ("SOURCE_SHA", SHA.into()),
                ("RELEASE_TAG", "v2.0.0".into()),
                ("RELEASE_VERSION", "2.0.0".into()),
                ("CRATE_NAME", "codebase-graph".into()),
                ("CRATE_VERSION", "2.0.0".into()),
                ("PREFLIGHT_RESULT", "skipped".into()),
                ("PREFLIGHT_ARTIFACT", "".into()),
                ("PREFLIGHT_RUN_ID", "".into()),
                ("PREFLIGHT_ATTEMPT", "".into()),
                ("MOCK_PREFLIGHT_FAILURE", "none".into()),
                ("MOCK_CURL_MODE", "absent".into()),
                ("MOCK_CARGO_PUBLISH_STATUS", "0".into()),
                ("MOCK_GIT_HEAD", SHA.into()),
                ("RELEASE_PR", "124".into()),
                ("VERIFIED_PR", "124".into()),
                ("RUNNER_TEMP", self.root.display().to_string()),
                ("GITHUB_OUTPUT", self.root.join("output").display().to_string()),
                (
                    "GITHUB_STEP_SUMMARY",
                    self.root.join("summary").display().to_string(),
                ),
            ])
            .envs(overrides.iter().copied());
        command.output().unwrap()
    }

    fn seed_preflight_report(&self, report: &Value) {
        let directory = self.root.join("dist/crate-preflight");
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("crate-preflight.json"), report.to_string()).unwrap();
    }

    fn execute_with_preflight(
        &self,
        script: &str,
        report: Option<Value>,
        overrides: &[(&str, &str)],
    ) -> Output {
        let report_path = self.root.join("dist/crate-preflight/crate-preflight.json");
        if let Some(report) = report {
            self.seed_preflight_report(&report);
        } else {
            let _ = fs::remove_file(report_path);
        }
        let mut env = vec![
            ("PREFLIGHT_RESULT", "success"),
            ("PREFLIGHT_ARTIFACT", "crate-preflight-42-3"),
            ("PREFLIGHT_RUN_ID", "42"),
            ("PREFLIGHT_ATTEMPT", "3"),
        ];
        env.extend_from_slice(overrides);
        self.execute(script, &env)
    }

    fn process_calls(&self) -> Vec<ProcessCall> {
        process_calls(&self.root.join("process-calls"))
    }

    fn release(&self) -> Value {
        serde_json::from_slice(&fs::read(self.root.join("release")).unwrap()).unwrap()
    }

    fn seed_release(&self, draft: bool, immutable: bool) {
        fs::write(
            self.root.join("ref"),
            json!({"object":{"type":"commit","sha":SHA}}).to_string(),
        )
        .unwrap();
        fs::write(self.root.join("release"), json!({"id":7,"tag_name":"v2.0.0","draft":draft,"prerelease":false,"immutable":immutable}).to_string()).unwrap();
    }

    fn seed_assets(&self) {
        for entry in fs::read_dir(self.root.join("dist/release-assets")).unwrap() {
            let entry = entry.unwrap();
            fs::copy(
                entry.path(),
                self.root.join("assets").join(entry.file_name()),
            )
            .unwrap();
        }
    }

    fn seed_partial_assets(&self) {
        let archive = crate::NATIVE_TARGETS[0].archive_name("2.0.0");
        fs::copy(
            self.root.join("dist/release-assets").join(&archive),
            self.root.join("assets").join(archive),
        )
        .unwrap();
    }

    fn calls(&self) -> String {
        fs::read_to_string(self.root.join("calls")).unwrap()
    }

    fn assert_no_writes(&self) {
        let calls = self.calls();
        assert!(
            !calls.contains("--method POST")
                && !calls.contains("--method PATCH")
                && !calls.contains("--method DELETE")
                && !calls.contains("release upload"),
            "{calls}"
        );
    }

    fn output(&self) -> String {
        fs::read_to_string(self.root.join("output")).unwrap()
    }

    fn resolve(&self, overrides: &[(&str, &str)]) -> Output {
        let mut env = vec![
            ("GITHUB_EVENT_NAME", "workflow_dispatch"),
            ("MANUAL_TAG", "v2.0.0"),
            ("MANUAL_SOURCE", "promote"),
            ("MANUAL_DRY_RUN", "false"),
            ("CI_RUN_ID", ""),
            ("VERIFIED_SHA", ""),
            ("RELEASE_PR", ""),
        ];
        env.extend_from_slice(overrides);
        self.execute(&step("release-target", "Resolve tag and source SHA"), &env)
    }

    fn clear_calls(&self) {
        fs::write(self.root.join("calls"), "").unwrap();
    }

    fn reset_tag_reads(&self) {
        let _ = fs::remove_file(self.root.join("tag-reads"));
    }

    fn assets_snapshot(&self) -> Vec<(String, Vec<u8>)> {
        let mut assets = fs::read_dir(self.root.join("assets"))
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                (
                    entry.file_name().to_string_lossy().into_owned(),
                    fs::read(entry.path()).unwrap(),
                )
            })
            .collect::<Vec<_>>();
        assets.sort_by(|left, right| left.0.cmp(&right.0));
        assets
    }

    fn release_snapshot(&self) -> Vec<u8> {
        fs::read(self.root.join("release")).unwrap()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn real_git() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|path| path.join("git"))
        .find(|path| path.is_file())
        .expect("Git is required by workflow tests")
}

fn guard() -> String {
    let action: yaml_serde::Value = yaml_serde::from_str(include_str!(
        "../../../../../../.github/actions/verified-release/action.yml"
    ))
    .unwrap();
    action["runs"]["steps"][0]["run"].as_str().unwrap().into()
}

fn step(job: &str, name: &str) -> String {
    let workflow: yaml_serde::Value = yaml_serde::from_str(include_str!(
        "../../../../../../.github/workflows/release.yml"
    ))
    .unwrap();
    workflow["jobs"][job]["steps"]
        .as_sequence()
        .unwrap()
        .iter()
        .find(|s| s["name"].as_str() == Some(name))
        .unwrap()["run"]
        .as_str()
        .unwrap()
        .into()
}

fn publisher() -> String {
    step("publish-release-assets", "Create only the verified release")
}

fn crate_preflight() -> String {
    step("crate-preflight", "Verify exact-source package and size")
}

fn crate_publisher() -> String {
    step("publish-crate", "Publish crates.io package")
}

fn finalize_release() -> String {
    step(
        "finalize-release",
        "Mark only the completed release PR tagged",
    )
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn resolver_ref(sha: &str) -> String {
    json!({"object":{"type":"commit","sha":sha}}).to_string()
}

fn assert_resolver_rejected(f: &Fixture, output: &Output) {
    assert!(
        !output.status.success(),
        "unexpected authorization: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(f.output().is_empty(), "{}", f.output());
    assert!(!f.root.join("summary").exists());
    f.assert_no_writes();
}

fn assert_publisher_rejected_without_mutation(
    f: &Fixture,
    output: &Output,
    release_before: &[u8],
    assets_before: &[(String, Vec<u8>)],
) {
    assert!(
        !output.status.success(),
        "unexpected upload: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert_eq!(f.release_snapshot(), release_before);
    assert_eq!(f.assets_snapshot(), assets_before);
    f.assert_no_writes();
}

fn assert_fresh_legacy_guard_precedes_upload(calls: &str) {
    let requests = calls.lines().collect::<Vec<_>>();
    let tag_reads = requests
        .iter()
        .enumerate()
        .filter(|(_, request)| **request == "api repos/owner/repo/git/ref/tags/v2.0.0")
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    assert_eq!(tag_reads.len(), 2, "{calls}");
    let main = requests
        .iter()
        .position(|request| *request == "api repos/owner/repo/git/ref/heads/main --jq .object.sha")
        .unwrap();
    let compare = requests
        .iter()
        .position(|request| {
            *request == format!("api repos/owner/repo/compare/{SHA}...{NEXT_MAIN} --jq .status")
        })
        .unwrap();
    let upload = requests
        .iter()
        .position(|request| request.starts_with("release upload v2.0.0 "))
        .unwrap();
    assert!(
        tag_reads[0] < tag_reads[1] && tag_reads[1] < main && main < compare && compare < upload,
        "{calls}"
    );
}

fn prepare_legacy_draft(f: &Fixture, tag_ref: &str, complete_assets: bool) {
    let output = f.resolve(&[("MOCK_REF", tag_ref)]);
    assert_success(&output);
    assert!(f.output().contains("should-publish=true\n"));
    assert!(f.output().contains("publish_assets=true\n"));
    f.seed_release(true, false);
    fs::write(f.root.join("ref"), tag_ref).unwrap();
    if complete_assets {
        f.seed_assets();
    } else {
        f.seed_partial_assets();
    }
    f.clear_calls();
    f.reset_tag_reads();
}

mod legacy;
mod preflight;
mod publication;
mod registry;

fn assert_cargo_sequence(f: &Fixture, second: &str) -> Vec<ProcessCall> {
    let calls = f.process_calls();
    assert_eq!(calls.len(), 3, "{calls:?}");
    assert_eq!(calls[0].program, "git");
    assert_eq!(calls[1].program, second);
    assert_eq!(calls[2].program, "cargo");
    calls
}
