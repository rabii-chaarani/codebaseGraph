use crate::args::validate_commit_sha;
use crate::graph_smoke::validate_mcp_smoke_output;
use crate::macos;
use crate::native_artifacts::validate_native_artifact_set;
use crate::native_artifacts::NativeProvenance;
use crate::native_capture::native_test_capture_command;
use crate::native_capture::native_test_command;
use crate::native_capture::record_native_test_cli_artifact;
use crate::native_capture::unique_native_test_cli;
use crate::native_package::create_native_archive;
use crate::native_package::extract_and_validate_native_archive;
#[cfg(unix)]
use crate::native_package::set_executable;
use crate::native_package::validate_internal_checksums;
use crate::native_package::write_internal_checksums;
use crate::native_target::NativeTarget;
use crate::native_target::NATIVE_TARGETS;
use crate::release_metadata::cargo_version;
use crate::release_metadata::dependency_version;
use crate::release_metadata::release_version_from_tag;
use crate::release_metadata::validate_crate_size;
use crate::release_metadata::CRATES_IO_PACKAGE_LIMIT_BYTES;
use crate::repo_checks::is_docs_helper_path;
use crate::repo_checks::release_gate;
use crate::support::sha256_file;
#[cfg(target_os = "macos")]
use crate::support::smoke_command;
use crate::support::unique_temp_dir;
use crate::workflows::check_workflow_policy;
use crate::workflows::crate_preflight_policy_valid;
use crate::workflows::native_retention_policy_valid;
use crate::workflows::workflow_yaml_error;
#[cfg(unix)]
use crate::workflows::yaml_path;
#[cfg(unix)]
use crate::workflows::yaml_step_by_id;
#[cfg(unix)]
use crate::workflows::yaml_step_by_name;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use yaml_serde::Value as YamlValue;

const GATE_FIXTURE_CHILD_MARKER: &str = ".cod107-gate-fixture-mode";
#[cfg(unix)]
const CI_REQUIRED_SHA: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
#[cfg(unix)]
const CI_REQUIRED_BASE: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
#[cfg(unix)]
const CI_REQUIRED_RUN_SHA: &str = "cccccccccccccccccccccccccccccccccccccccc";

fn release_gate_fixture() -> PathBuf {
    let root = unique_temp_dir("cod107_release_gate_fixture").unwrap();
    let project = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    for relative in [
        "SECURITY.md",
        "Cargo.toml",
        "crates/k-wiki/Cargo.toml",
        "release-please-config.json",
        ".github/workflows/ci.yml",
        ".github/workflows/native.yml",
        ".github/workflows/release.yml",
        "src/lib.rs",
        "src/adapters/cli/mod.rs",
    ] {
        let source = project.join(relative);
        let destination = root.join(relative);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(&source, &destination).unwrap_or_else(|error| {
            panic!(
                "could not copy gate fixture file {}: {error}",
                source.display()
            )
        });
    }
    fs::create_dir_all(root.join("docs")).unwrap();
    root
}

fn write_gate_fixture_file(root: &Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn execute_gate_fixture_child() -> bool {
    let Ok(mode) = fs::read_to_string(GATE_FIXTURE_CHILD_MARKER) else {
        return false;
    };
    let mode = mode.trim();
    let (route, outcome) = mode.split_once(':').expect("valid gate fixture child mode");
    let production = match route {
        "ordinary" => false,
        "production" => true,
        _ => panic!("unknown gate fixture route {route}"),
    };
    let expected_success = match outcome {
        "pass" => true,
        "reject" => false,
        _ => panic!("unknown gate fixture outcome {outcome}"),
    };
    let args = if production {
        [
            "--production".to_string(),
            "--confirm".to_string(),
            "release-environment".to_string(),
            "--confirm".to_string(),
            "private-vulnerability-reporting".to_string(),
        ]
        .to_vec()
    } else {
        Vec::new()
    };
    let result = release_gate(args);
    assert_eq!(
        result.is_ok(),
        expected_success,
        "release_gate returned {result:?} for {route}:{outcome}"
    );
    true
}

fn run_gate_fixture_route(
    test_name: &str,
    root: &Path,
    production: bool,
    expected_success: bool,
    expected_diagnostics: &[&str],
    forbidden_diagnostics: &[&str],
) -> String {
    let route = if production { "production" } else { "ordinary" };
    let outcome = if expected_success { "pass" } else { "reject" };
    fs::write(
        root.join(GATE_FIXTURE_CHILD_MARKER),
        format!("{route}:{outcome}"),
    )
    .unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test_name, "--nocapture"])
        .current_dir(root)
        .output()
        .unwrap_or_else(|error| panic!("could not run gate fixture child: {error}"));
    let report = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.status.success(),
        "gate fixture child failed for {route}:\n{report}"
    );
    if expected_success {
        assert!(report.contains("release gate passed"), "{report}");
    }
    for diagnostic in expected_diagnostics {
        assert!(
            report.contains(diagnostic),
            "missing {diagnostic:?}:\n{report}"
        );
    }
    for diagnostic in forbidden_diagnostics {
        assert!(
            !report.contains(diagnostic),
            "unexpected {diagnostic:?}:\n{report}"
        );
    }
    report
}

fn symlink_privilege_unavailable(error: &std::io::Error) -> bool {
    #[cfg(windows)]
    {
        return error.raw_os_error() == Some(1314);
    }
    #[cfg(not(windows))]
    {
        let _ = error;
        false
    }
}

fn symlink_file(target: &Path, link: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link)
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_file(target, link)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (target, link);
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "symlinks are unsupported on this host",
        ))
    }
}

fn symlink_dir(target: &Path, link: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link)
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_dir(target, link)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (target, link);
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "symlinks are unsupported on this host",
        ))
    }
}

fn mcp_smoke_output(exit_code: i32, stdout: &str) -> Output {
    #[cfg(unix)]
    fn status(exit_code: i32) -> ExitStatus {
        use std::os::unix::process::ExitStatusExt;
        ExitStatus::from_raw(exit_code << 8)
    }

    #[cfg(windows)]
    fn status(exit_code: i32) -> ExitStatus {
        use std::os::windows::process::ExitStatusExt;
        ExitStatus::from_raw(exit_code as u32)
    }

    Output {
        status: status(exit_code),
        stdout: stdout.as_bytes().to_vec(),
        stderr: Vec::new(),
    }
}

fn valid_mcp_smoke_stdout() -> String {
    concat!(
        r#"{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-11-25","capabilities":{},"serverInfo":{"name":"codebase-graph","version":"4.0.3"}}}"#,
        "\n",
        r#"{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"graph_search","description":"Search graph"}]}}"#,
    )
    .to_string()
}

#[test]
fn mcp_smoke_accepts_valid_initialize_and_tools() {
    assert!(validate_mcp_smoke_output(&mcp_smoke_output(0, &valid_mcp_smoke_stdout())).is_ok());
}

#[test]
fn mcp_smoke_rejects_nonzero_child_with_success_payload() {
    let error = validate_mcp_smoke_output(&mcp_smoke_output(
        7,
        &format!(
            "{}\nMCP server stopped with an error",
            valid_mcp_smoke_stdout()
        ),
    ))
    .unwrap_err();
    assert!(error.contains("status"));
    assert!(error.contains("graph_search"));
}

#[test]
fn mcp_smoke_rejects_errors_missing_malformed_duplicate_and_decoy_responses() {
    let valid = valid_mcp_smoke_stdout();
    let initialize = valid.lines().next().unwrap();
    let tools = valid.lines().nth(1).unwrap();
    let cases = [
        ("zero-status JSON-RPC error", format!("{initialize}\n{{\"jsonrpc\":\"2.0\",\"id\":2,\"error\":{{\"message\":\"graph_search failed\"}}}}")),
        ("missing initialize", tools.to_string()),
        ("missing tools response", initialize.to_string()),
        ("malformed JSON", format!("{initialize}\n{{\"jsonrpc\":\"2.0\",")),
        ("non-object protocol data", format!("{initialize}\n[]\n{tools}")),
        ("wrong response ID", format!("{initialize}\n{{\"jsonrpc\":\"2.0\",\"id\":3,\"result\":{{\"tools\":[{{\"name\":\"graph_search\"}}]}}}}")),
        ("duplicate response ID", format!("{initialize}\n{initialize}\n{tools}")),
        ("description-only decoy", format!("{initialize}\n{{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{{\"tools\":[{{\"name\":\"not_graph_search\",\"description\":\"graph_search\"}}]}}}}")),
    ];
    for (label, stdout) in cases {
        assert!(
            validate_mcp_smoke_output(&mcp_smoke_output(0, &stdout)).is_err(),
            "accepted {label}"
        );
    }
}

#[test]
fn workflow_yaml_validation_rejects_unindented_heredoc_body() {
    let invalid = "jobs:\n  build:\n    steps:\n      - run: |\n          cat <<'EOF'\nbody\nEOF\n";
    let valid = "jobs:\n  build:\n    steps:\n      - run: |\n          cat <<'EOF'\n          body\n          EOF\n";

    assert!(workflow_yaml_error(invalid).is_some());
    assert!(workflow_yaml_error(valid).is_none());
}

#[test]
fn native_target_contract_maps_names_and_binaries() {
    assert_eq!(
        NativeTarget::parse("macos-arm64").unwrap().binary_names(),
        ("codebase-graph", "k-wiki")
    );
    assert_eq!(
        NativeTarget::parse("windows-x86_64")
            .unwrap()
            .binary_names(),
        ("codebase-graph.exe", "k-wiki.exe")
    );
    assert!(NativeTarget::parse("linux-arm64").is_err());
    assert!(NativeTarget::parse("linux-x86_64").is_err());
    assert!(NativeTarget::parse("macos-x86_64").is_err());
}

#[test]
fn windows_native_tests_forward_bundled_extensions() {
    let windows = native_test_command(NativeTarget::WindowsX86_64);
    assert!(windows
        .windows(2)
        .any(|pair| pair == ["--profile", "native-tests"]));
    assert!(!windows.contains(&"--release"));
    assert!(windows
        .contains(&"codebase-graph/bundled-windows-extensions,k-wiki/bundled-windows-extensions"));

    let macos = native_test_command(NativeTarget::MacosArm64);
    assert!(!macos.contains(&"--features"));
    assert!(!macos.contains(&"--release"));
    assert!(macos.contains(&"--profile"));
}

#[test]
fn native_capture_reuses_the_exact_test_profile_and_features() {
    for target in NATIVE_TARGETS {
        let test = native_test_command(target);
        let capture = native_test_capture_command(target);
        assert_eq!(&capture[..test.len()], test);
        assert_eq!(
            &capture[test.len()..],
            ["--no-run", "--message-format=json-render-diagnostics"]
        );
    }
}

#[test]
fn native_capture_requires_unique_source_bound_normal_cli_artifact() {
    let root = unique_temp_dir("native_cli_capture").unwrap();
    let manifest = root.join("Cargo.toml");
    let unrelated = root.join("other.toml");
    let executable = root.join("normal-cli");
    let second = root.join("second-cli");
    for path in [&manifest, &unrelated, &executable, &second] {
        fs::write(path, b"fixture").unwrap();
    }
    let manifest = fs::canonicalize(manifest).unwrap();
    let mut candidates = BTreeSet::new();
    let valid = json!({"reason":"compiler-artifact","manifest_path":manifest,
        "target":{"name":"codebase-graph","kind":["bin"]},
        "profile":{"test":false},"executable":executable});
    let mut harness = valid.clone();
    harness["profile"]["test"] = json!(true);
    let mut wrong = valid.clone();
    wrong["manifest_path"] = json!(unrelated);
    for message in [&harness, &wrong, &json!({"reason":"build-finished"})] {
        record_native_test_cli_artifact(message, &manifest, &mut candidates).unwrap();
    }
    assert!(unique_native_test_cli(candidates.clone()).is_err());
    record_native_test_cli_artifact(&valid, &manifest, &mut candidates).unwrap();
    record_native_test_cli_artifact(&valid, &manifest, &mut candidates).unwrap();
    assert_eq!(
        unique_native_test_cli(candidates.clone()).unwrap(),
        fs::canonicalize(&executable).unwrap()
    );
    let mut missing = valid.clone();
    missing["executable"] = Value::Null;
    assert!(record_native_test_cli_artifact(&missing, &manifest, &mut candidates).is_err());
    let mut ambiguous = valid;
    ambiguous["executable"] = json!(second);
    record_native_test_cli_artifact(&ambiguous, &manifest, &mut candidates).unwrap();
    assert!(unique_native_test_cli(candidates).is_err());
    fs::remove_dir_all(root).unwrap();
}

fn release_gate_source_sha_fixture() -> (PathBuf, String) {
    let root = release_gate_fixture();
    let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for relative in [
        ".release-please-manifest.json",
        "Cargo.lock",
        "CHANGELOG.md",
        "crates/xtask/Cargo.toml",
    ] {
        let source = project.join(relative);
        let destination = root.join(relative);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(source, destination).unwrap();
    }
    for args in [
        vec!["init", "--quiet", "-b", "main"],
        vec!["add", "--all"],
        vec![
            "-c",
            "user.name=COD-110 tests",
            "-c",
            "user.email=cod110@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "release gate source fixture",
        ],
    ] {
        let output = Command::new("git")
            .arg("-C")
            .arg(&root)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let head = Command::new("git")
        .args(["-C", root.to_str().unwrap(), "rev-parse", "HEAD"])
        .output()
        .unwrap();
    assert!(head.status.success());
    let sha = String::from_utf8(head.stdout).unwrap().trim().to_string();
    (root, sha)
}

#[test]
fn release_gate_source_sha_binding_uses_current_process_checkout() {
    if let Ok(source_sha) = std::env::var("COD110_GATE_CHILD_SHA") {
        let argument = if source_sha == "mismatch" {
            "0".repeat(40)
        } else {
            source_sha.clone()
        };
        let result = release_gate(vec!["--source-sha".to_string(), argument]);
        if source_sha == "invalid" {
            assert!(result
                .unwrap_err()
                .contains("full 40-character hexadecimal commit"));
        } else if source_sha == "mismatch" {
            assert!(result
                .unwrap_err()
                .contains("HEAD does not match --source-sha"));
        } else {
            assert!(
                result.is_ok() || result.as_ref().unwrap_err() == "release gate failed",
                "release-gate source binding failed: {result:?}"
            );
        }
        return;
    }

    let (root, sha) = release_gate_source_sha_fixture();
    for case in [&sha, "mismatch", "invalid"] {
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::release_gate_source_sha_binding_uses_current_process_checkout",
                "--nocapture",
            ])
            .current_dir(&root)
            .env("COD110_GATE_CHILD_SHA", case)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "source SHA child failed for {case}:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn release_gate_candidate_requires_source_sha() {
    assert!(release_gate(vec!["--release-candidate".to_string()])
        .unwrap_err()
        .contains("--release-candidate requires --source-sha"));
}

#[test]
fn release_gate_source_sha_option_rejects_missing_and_duplicate_values() {
    assert!(release_gate(vec!["--source-sha".to_string()])
        .unwrap_err()
        .contains("--source-sha requires a value"));
    let sha = "a".repeat(40);
    assert!(release_gate(vec![
        "--source-sha".to_string(),
        sha.clone(),
        "--source-sha".to_string(),
        sha,
    ])
    .unwrap_err()
    .contains("may only be provided once"));
}

#[test]
fn ordinary_release_version_readers_keep_existing_permissive_manifest_behavior() {
    let root = unique_temp_dir("cod110_ordinary_version_readers").unwrap();
    let manifest = root.join("Cargo.toml");
    fs::write(&manifest, "version = \"01.2.3\"\n").unwrap();
    assert_eq!(cargo_version(&manifest).unwrap(), "01.2.3");
    let dependency_manifest = root.join("wiki-Cargo.toml");
    fs::write(
        &dependency_manifest,
        "codebase-graph = { version = \"01.2.3\", path = \"../..\" }\n",
    )
    .unwrap();
    assert_eq!(
        dependency_version(&dependency_manifest, "codebase-graph").unwrap(),
        "01.2.3"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn release_identity_validation_is_strict() {
    assert_eq!(release_version_from_tag("v1.2.3").unwrap(), "1.2.3");
    assert!(release_version_from_tag("1.2.3").is_err());
    assert!(release_version_from_tag("v1.2").is_err());
    assert!(release_version_from_tag("v01.2.3").is_err());
    assert!(validate_commit_sha("0123456789abcdef0123456789abcdef01234567").is_ok());
    assert!(validate_commit_sha("abc").is_err());
}

#[test]
fn archive_contract_rejects_unexpected_entries() {
    let temp = unique_temp_dir("xtask_archive_contract").unwrap();
    let package = temp.join("package");
    fs::create_dir_all(&package).unwrap();
    for (name, _) in NativeTarget::MacosArm64.package_files() {
        fs::write(package.join(name), name).unwrap();
    }
    let archive = temp.join("artifact.tar.gz");
    create_native_archive(&package, &archive, NativeTarget::MacosArm64).unwrap();
    let extracted = temp.join("extracted");
    let error = extract_and_validate_native_archive(&archive, NativeTarget::MacosArm64, &extracted)
        .unwrap_err();
    assert!(error.contains("checksums.txt") || error.contains("SHA256"));
    fs::remove_dir_all(temp).unwrap();
}

#[cfg(target_os = "macos")]
#[test]
fn macos_smoke_commands_use_a_fixture_home_and_system_path() {
    let fixture = unique_temp_dir("xtask_smoke_env").unwrap();
    let command = smoke_command(Path::new("/usr/bin/true"), &fixture).unwrap();
    let environment = command
        .get_envs()
        .collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(
        environment.get(std::ffi::OsStr::new("HOME")),
        Some(&Some(fixture.join("smoke-home").as_os_str()))
    );
    assert_eq!(
        environment.get(std::ffi::OsStr::new("PATH")),
        Some(&Some(std::ffi::OsStr::new("/usr/bin:/bin:/usr/sbin:/sbin")))
    );
    fs::remove_dir_all(fixture).unwrap();
}

#[test]
fn native_payload_integrity_covers_runtime_files_and_preserves_windows_inventory() {
    let temp = unique_temp_dir("xtask_payload_integrity").unwrap();
    let target = NativeTarget::MacosArm64;
    for name in target.payload_files() {
        fs::write(temp.join(name), name).unwrap();
    }
    write_internal_checksums(&temp, target).unwrap();
    validate_internal_checksums(&temp, target).unwrap();
    for name in macos::PAYLOAD_FILES {
        fs::write(temp.join(name), b"corrupt").unwrap();
        assert!(validate_internal_checksums(&temp, target).is_err());
        fs::write(temp.join(name), name).unwrap();
    }
    assert_eq!(
        NativeTarget::WindowsX86_64.payload_files(),
        ["codebase-graph.exe", "k-wiki.exe"]
    );
    fs::remove_dir_all(temp).unwrap();
}

#[test]
fn complete_artifact_set_rejects_mixed_provenance() {
    let temp = unique_temp_dir("xtask_artifact_set").unwrap();
    let version = "1.2.3";
    let commit_sha = "0123456789abcdef0123456789abcdef01234567";
    for target in NATIVE_TARGETS {
        write_test_artifact(&temp, target, version, commit_sha);
    }
    validate_native_artifact_set(&temp, version, commit_sha).unwrap();

    let provenance_path = temp.join("native-macos-arm64/provenance.json");
    let mut provenance: NativeProvenance =
        serde_json::from_slice(&fs::read(&provenance_path).unwrap()).unwrap();
    provenance.commit_sha = "ffffffffffffffffffffffffffffffffffffffff".to_string();
    fs::write(
        &provenance_path,
        serde_json::to_vec_pretty(&provenance).unwrap(),
    )
    .unwrap();
    let error = validate_native_artifact_set(&temp, version, commit_sha).unwrap_err();
    assert!(error.contains("mixed release provenance"));
    fs::remove_dir_all(temp).unwrap();
}

fn write_test_artifact(root: &Path, target: NativeTarget, version: &str, commit_sha: &str) {
    let artifact_dir = root.join(format!("native-{}", target.as_str()));
    let package = artifact_dir.join("package");
    fs::create_dir_all(&package).unwrap();
    let (graph_name, wiki_name) = target.binary_names();
    fs::write(package.join(graph_name), b"graph").unwrap();
    fs::write(package.join(wiki_name), b"wiki").unwrap();
    fs::write(package.join("install.sh"), b"installer").unwrap();
    fs::write(package.join("install.ps1"), b"installer").unwrap();
    if target == NativeTarget::MacosArm64 {
        for name in macos::PAYLOAD_FILES {
            fs::write(package.join(name), name).unwrap();
        }
    }
    write_internal_checksums(&package, target).unwrap();
    let archive_name = target.archive_name(version);
    let archive_path = artifact_dir.join(&archive_name);
    create_native_archive(&package, &archive_path, target).unwrap();
    fs::remove_dir_all(&package).unwrap();
    let archive_sha256 = sha256_file(&archive_path).unwrap();
    fs::write(
        artifact_dir.join(format!("{archive_name}.sha256")),
        format!("{archive_sha256}  {archive_name}\n"),
    )
    .unwrap();
    let provenance = NativeProvenance {
        schema_version: 1,
        commit_sha: commit_sha.to_string(),
        version: version.to_string(),
        target: target.as_str().to_string(),
        archive: archive_name,
        archive_sha256,
    };
    fs::write(
        artifact_dir.join("provenance.json"),
        serde_json::to_vec_pretty(&provenance).unwrap(),
    )
    .unwrap();
}

#[cfg(unix)]
struct NativeRetentionInput<'a> {
    event_name: Option<&'a str>,
    git_ref: Option<&'a str>,
    repository: Option<&'a str>,
    event_json: Option<&'a [u8]>,
    missing_event_file: bool,
    missing_event_path: bool,
    missing_output: bool,
    output_path_is_directory: bool,
}

#[cfg(unix)]
fn run_native_retention_script(script: &str, input: NativeRetentionInput<'_>) -> (Output, String) {
    let NativeRetentionInput {
        event_name,
        git_ref,
        repository,
        event_json,
        missing_event_file,
        missing_event_path,
        missing_output,
        output_path_is_directory,
    } = input;
    let root = unique_temp_dir("native_retention_step").unwrap();
    let event_path = root.join("event.json");
    if let Some(payload) = event_json {
        fs::write(&event_path, payload).unwrap();
    }
    let output_path = root.join("github-output");
    if output_path_is_directory {
        fs::create_dir(&output_path).unwrap();
    }
    let event_path = if missing_event_file {
        root.join("missing-event.json")
    } else {
        event_path
    };
    let mut command = Command::new("bash");
    command
        .arg("-c")
        .arg(script)
        .current_dir(&root)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env_remove("BASH_ENV");
    if missing_event_path {
        command.env_remove("GITHUB_EVENT_PATH");
    } else {
        command.env("GITHUB_EVENT_PATH", &event_path);
    }
    if let Some(value) = event_name {
        command.env("GITHUB_EVENT_NAME", value);
    } else {
        command.env_remove("GITHUB_EVENT_NAME");
    }
    if let Some(value) = git_ref {
        command.env("GITHUB_REF", value);
    } else {
        command.env_remove("GITHUB_REF");
    }
    if let Some(value) = repository {
        command.env("GITHUB_REPOSITORY", value);
    } else {
        command.env_remove("GITHUB_REPOSITORY");
    }
    if missing_output {
        command.env_remove("GITHUB_OUTPUT");
    } else {
        command.env("GITHUB_OUTPUT", &output_path);
    }
    let output = command.output().unwrap();
    let output_text = fs::read_to_string(&output_path).unwrap_or_default();
    fs::remove_dir_all(root).unwrap();
    (output, output_text)
}

#[cfg(unix)]
fn native_retention_step(ci: &YamlValue) -> &str {
    yaml_step_by_id(
        yaml_path(ci, &["jobs", "native_retention"]).unwrap(),
        "decision",
    )
    .and_then(|step| yaml_path(step, &["run"]))
    .and_then(YamlValue::as_str)
    .unwrap()
}

#[cfg(unix)]
fn retention_pr_event(
    action: &str,
    head: &str,
    base: &str,
    head_repo: &str,
    base_repo: &str,
) -> Value {
    json!({
        "action": action,
        "pull_request": {
            "head": {"ref": head, "repo": {"full_name": head_repo}},
            "base": {"ref": base, "repo": {"full_name": base_repo}}
        }
    })
}

#[cfg(unix)]
fn assert_retention_result(
    script: &str,
    event_name: &str,
    git_ref: &str,
    event_json: &[u8],
    expected: bool,
) {
    let (output, value) = run_native_retention_script(
        script,
        NativeRetentionInput {
            event_name: Some(event_name),
            git_ref: Some(git_ref),
            repository: Some("rabii-chaarani/codebaseGraph"),
            event_json: Some(event_json),
            missing_event_file: false,
            missing_event_path: false,
            missing_output: false,
            output_path_is_directory: false,
        },
    );
    assert!(
        output.status.success(),
        "retention selector failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        value,
        format!("retain={}\n", if expected { "true" } else { "false" }),
        "event={event_name} ref={git_ref} expected={expected} payload={}",
        String::from_utf8_lossy(event_json)
    );
}

#[cfg(unix)]
struct WorkflowStepRun {
    output: Output,
    calls: String,
    stdout_files: Vec<(String, Vec<u8>)>,
}

#[cfg(unix)]
fn run_ci_step(
    script: &str,
    envs: &[(&str, &str)],
    files: &[(&str, &[u8])],
    gh_cases: &[(&str, &str, i32)],
    git_cases: &[(&str, &str, i32)],
    cargo_case: Option<(&str, &str, i32)>,
) -> WorkflowStepRun {
    let root = crate::unique_temp_dir("cod108_workflow_step").unwrap();
    let bin = root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let calls_path = root.join("calls");
    fs::write(&calls_path, "").unwrap();
    fs::create_dir_all(root.join("cod108")).unwrap();
    let write_stub = |name: &str, header: &str, cases: &[(&str, &str, i32)]| {
        let mut body = header.to_string();
        for (index, (request, response, exit)) in cases.iter().enumerate() {
            let path = root.join(format!("{name}-response-{index}"));
            fs::write(&path, response.as_bytes()).unwrap();
            let _ = path;
            if request.contains(' ') {
                body.push_str(&format!(
                    "  '{request}') cat \"$RUNNER_TEMP/{name}-response-{index}\"; exit {exit} ;;\n"
                ));
            } else {
                body.push_str(&format!(
                    "  *{request}*) cat \"$RUNNER_TEMP/{name}-response-{index}\"; exit {exit} ;;\n"
                ));
            }
        }
        body.push_str(&format!(
            "  *) echo \"Unexpected {name} request: $*\" >&2; exit 97 ;;\nesac\n"
        ));
        let path = bin.join(name);
        fs::write(&path, body).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    };
    write_stub("gh", "#!/bin/bash\nset -euo pipefail\nprintf 'gh %s\\n' \"$*\" >> \"$RUNNER_TEMP/calls\"\ncase \"$*\" in\n", gh_cases);
    write_stub("git", "#!/bin/bash\nset -euo pipefail\nprintf 'git %s\\n' \"$*\" >> \"$RUNNER_TEMP/calls\"\ncase \"$*\" in\n", git_cases);
    if let Some((request, response, exit)) = cargo_case {
        write_stub("cargo", "#!/bin/bash\nset -euo pipefail\nprintf 'cargo cwd=%s argv=%s\\n' \"$PWD\" \"$*\" >> \"$RUNNER_TEMP/calls\"\ncase \"$*\" in\n", &[ (request,response,exit) ]);
    } else {
        write_stub("cargo", "#!/bin/bash\nset -euo pipefail\nprintf 'cargo cwd=%s argv=%s\\n' \"$PWD\" \"$*\" >> \"$RUNNER_TEMP/calls\"\ncase \"$*\" in\n", &[]);
    }
    let workspace = root.join("workspace");
    fs::create_dir_all(workspace.join("trusted-base/crates/xtask/src")).unwrap();
    fs::create_dir_all(workspace.join("git-objects")).unwrap();
    fs::write(
        workspace.join("trusted-base/crates/xtask/src/ci.rs"),
        b"fixture trusted classifier path",
    )
    .unwrap();
    for (relative, contents) in files {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }
    let events_path = root.join("event.json");
    let event = envs
        .iter()
        .find(|(key, _)| *key == "GITHUB_EVENT_JSON")
        .map(|(_, value)| *value)
        .unwrap_or("{}");
    fs::write(&events_path, event).unwrap();
    let mut command = Command::new("bash");
    command
        .arg("-c")
        .arg(script)
        .current_dir(&workspace)
        .env_clear()
        .env(
            "PATH",
            std::env::join_paths(
                std::iter::once(bin.clone())
                    .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
            )
            .unwrap(),
        )
        .env("RUNNER_TEMP", &root)
        .env("GITHUB_EVENT_PATH", &events_path)
        .env("GITHUB_OUTPUT", root.join("output"))
        .env("GITHUB_STEP_SUMMARY", root.join("summary"))
        .env("GITHUB_WORKSPACE", &workspace)
        .env("GITHUB_REPOSITORY", "owner/repo")
        .env("GITHUB_REPOSITORY_ID", "12345")
        .env("REPOSITORY_ID", "12345")
        .env("GITHUB_EVENT_NAME", "pull_request")
        .env("GITHUB_SHA", CI_REQUIRED_SHA)
        .env("GITHUB_REF", "refs/pull/124/merge")
        .env("BASH_ENV", "")
        .env("GH_TOKEN", "fixture-token");
    for (key, value) in envs {
        if *key != "GITHUB_EVENT_JSON" {
            command.env(key, value);
        }
    }
    let output = command.output().unwrap();
    let calls = fs::read_to_string(&calls_path).unwrap_or_default();
    let stdout_files = [
        "output",
        "summary",
        "cod108/decision.json",
        "cod108/decision.next",
        "cod108/pr.json",
        "cod108/main.json",
        "cod108/classifier.json",
    ]
    .into_iter()
    .filter_map(|relative| {
        fs::read(root.join(relative))
            .ok()
            .map(|bytes| (relative.to_string(), bytes))
    })
    .collect();
    let _ = fs::remove_dir_all(root);
    WorkflowStepRun {
        output,
        calls,
        stdout_files,
    }
}

#[cfg(unix)]
struct RepositoryPolicyRun {
    purpose: Output,
    policy: Option<Output>,
    calls: String,
    output: String,
}

#[cfg(unix)]
struct RepositoryPolicyCase<'a> {
    event_name: &'a str,
    github_ref: &'a str,
    repository: &'a str,
    repository_id: &'a str,
    tested_sha: &'a str,
    event: &'a Value,
    live_pr: Option<&'a Value>,
    gh_exit: i32,
    purpose_override: Option<&'a str>,
}

#[cfg(unix)]
fn run_repository_policy_body(
    ci: &YamlValue,
    case: RepositoryPolicyCase<'_>,
) -> RepositoryPolicyRun {
    let RepositoryPolicyCase {
        event_name,
        github_ref,
        repository,
        repository_id,
        tested_sha,
        event,
        live_pr,
        gh_exit,
        purpose_override,
    } = case;
    let root = unique_temp_dir("repository_policy_body").unwrap();
    let bin = root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(root.join("calls"), "").unwrap();
    fs::write(root.join("output"), "").unwrap();
    fs::write(root.join("event.json"), serde_json::to_vec(event).unwrap()).unwrap();
    if let Some(live_pr) = live_pr {
        fs::write(
            root.join("live-pr.json"),
            serde_json::to_vec(live_pr).unwrap(),
        )
        .unwrap();
    }
    let gh = "#!/bin/bash\nset -euo pipefail\nprintf 'gh %s\\n' \"$*\" >> \"$RUNNER_TEMP/calls\"\ncase \"$*\" in\n  \"api repos/$GITHUB_REPOSITORY/pulls/124\")\n    [[ \"$MOCK_GH_EXIT\" == 0 ]] || { echo 'mock API failure' >&2; exit \"$MOCK_GH_EXIT\"; }\n    cat \"$RUNNER_TEMP/live-pr.json\" ;;\n  *) echo \"Unexpected GitHub request: $*\" >&2; exit 97 ;;\nesac\n";
    let cargo = "#!/bin/bash\nset -euo pipefail\nprintf 'cargo cwd=%s argv=%s\\n' \"$PWD\" \"$*\" >> \"$RUNNER_TEMP/calls\"\n[[ \"$*\" == \"run -p xtask --locked -- release-gate --source-sha $TESTED_SHA\" || \"$*\" == \"run -p xtask --locked -- release-gate --source-sha $TESTED_SHA --release-candidate\" ]] || { echo \"Unexpected Cargo invocation: $*\" >&2; exit 97; }\nexit \"$MOCK_CARGO_EXIT\"\n";
    for (name, body) in [("gh", gh), ("cargo", cargo)] {
        let path = bin.join(name);
        fs::write(&path, body).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let purpose = yaml_step_by_id(
        yaml_path(ci, &["jobs", "repository-policy"]).unwrap(),
        "purpose",
    )
    .and_then(|step| yaml_path(step, &["run"]))
    .and_then(YamlValue::as_str)
    .unwrap();
    let policy_step = yaml_step_by_name(
        yaml_path(ci, &["jobs", "repository-policy"]).unwrap(),
        "Check repository release policy",
    )
    .unwrap();
    let policy = yaml_path(policy_step, &["run"])
        .and_then(YamlValue::as_str)
        .unwrap();
    let base_path = std::env::split_paths(&std::env::var_os("PATH").unwrap()).collect::<Vec<_>>();
    let path = std::env::join_paths(std::iter::once(bin).chain(base_path)).unwrap();
    let run_step = |script: &str, candidate: &str| {
        Command::new("bash")
            .arg("-c")
            .arg(script)
            .current_dir(&root)
            .env_clear()
            .env("PATH", &path)
            .env("BASH_ENV", "")
            .env("RUNNER_TEMP", &root)
            .env("GITHUB_EVENT_PATH", root.join("event.json"))
            .env("GITHUB_OUTPUT", root.join("output"))
            .env("GITHUB_EVENT_NAME", event_name)
            .env("GITHUB_REPOSITORY", repository)
            .env("REPOSITORY_ID", repository_id)
            .env("GITHUB_REPOSITORY_ID", repository_id)
            .env("GITHUB_SHA", tested_sha)
            .env("GITHUB_REF", github_ref)
            .env("GH_TOKEN", "fixture-only")
            .env("MOCK_GH_EXIT", gh_exit.to_string())
            .env("MOCK_CARGO_EXIT", "0")
            .env("TESTED_SHA", tested_sha)
            .env("RELEASE_CANDIDATE", candidate)
            .output()
            .unwrap()
    };
    let purpose_output = run_step(purpose, "false");
    let candidate = purpose_override.map(str::to_string).or_else(|| {
        fs::read_to_string(root.join("output"))
            .ok()?
            .lines()
            .find_map(|line| line.strip_prefix("release-candidate=").map(str::to_string))
    });
    let policy_output = if purpose_output.status.success() {
        candidate
            .as_deref()
            .map(|candidate| run_step(policy, candidate))
    } else {
        None
    };
    let calls = fs::read_to_string(root.join("calls")).unwrap_or_default();
    let output = fs::read_to_string(root.join("output")).unwrap_or_default();
    let result = RepositoryPolicyRun {
        purpose: purpose_output,
        policy: policy_output,
        calls,
        output,
    };
    let _ = fs::remove_dir_all(root);
    result
}

#[cfg(unix)]
#[test]
fn repository_policy_executes_actual_purpose_and_tested_source_bodies() {
    let ci = valid_ci_workflow();
    let mut event = github_pr(124, CI_REQUIRED_BASE, CI_REQUIRED_SHA, "labeled");
    event["pull_request"]["user"]["id"] = json!(123);
    event["pull_request"]["user"]["login"] = json!("not-release-bot");
    event["pull_request"]["labels"] = json!([]);
    let untrusted_live = event["pull_request"].clone();
    let mixed = run_repository_policy_body(
        &ci,
        RepositoryPolicyCase {
            event_name: "pull_request",
            github_ref: "refs/pull/124/merge",
            repository: "owner/repo",
            repository_id: "12345",
            tested_sha: CI_REQUIRED_SHA,
            event: &event,
            live_pr: Some(&untrusted_live),
            gh_exit: 0,
            purpose_override: None,
        },
    );
    assert!(
        mixed.purpose.status.success(),
        "{}",
        String::from_utf8_lossy(&mixed.purpose.stderr)
    );
    assert!(
        mixed.output.contains("release-candidate=true\n"),
        "{}",
        mixed.output
    );
    assert!(
        mixed.policy.as_ref().unwrap().status.success(),
        "{}",
        String::from_utf8_lossy(&mixed.policy.as_ref().unwrap().stderr)
    );
    assert!(
        mixed.calls.contains("gh api repos/owner/repo/pulls/124"),
        "{}",
        mixed.calls
    );
    assert!(
        mixed.calls.contains("--release-candidate"),
        "{}",
        mixed.calls
    );
    assert!(mixed.calls.contains(CI_REQUIRED_SHA), "{}", mixed.calls);

    let mut ordinary = event.clone();
    ordinary["pull_request"]["head"]["ref"] = json!("ordinary-feature");
    let ordinary_live = ordinary["pull_request"].clone();
    let result = run_repository_policy_body(
        &ci,
        RepositoryPolicyCase {
            event_name: "pull_request",
            github_ref: "refs/pull/124/merge",
            repository: "owner/repo",
            repository_id: "12345",
            tested_sha: CI_REQUIRED_SHA,
            event: &ordinary,
            live_pr: Some(&ordinary_live),
            gh_exit: 0,
            purpose_override: None,
        },
    );
    assert!(
        result.purpose.status.success(),
        "{}",
        String::from_utf8_lossy(&result.purpose.stderr)
    );
    assert!(
        result.output.contains("release-candidate=false\n"),
        "{}",
        result.output
    );
    assert!(result.policy.as_ref().unwrap().status.success());
    assert!(
        !result.calls.contains("--release-candidate"),
        "{}",
        result.calls
    );

    let mut fork = event.clone();
    fork["pull_request"]["head"]["repo"]["full_name"] = json!("fork/repo");
    fork["pull_request"]["head"]["repo"]["id"] = json!(67890);
    let fork_live = fork["pull_request"].clone();
    let result = run_repository_policy_body(
        &ci,
        RepositoryPolicyCase {
            event_name: "pull_request",
            github_ref: "refs/pull/124/merge",
            repository: "owner/repo",
            repository_id: "12345",
            tested_sha: CI_REQUIRED_SHA,
            event: &fork,
            live_pr: Some(&fork_live),
            gh_exit: 0,
            purpose_override: None,
        },
    );
    assert!(
        result.purpose.status.success(),
        "{}",
        String::from_utf8_lossy(&result.purpose.stderr)
    );
    assert!(
        result.output.contains("release-candidate=false\n"),
        "{}",
        result.output
    );
    assert!(result.policy.as_ref().unwrap().status.success());
    assert!(
        !result.calls.contains("--release-candidate"),
        "{}",
        result.calls
    );

    let mut mismatch_live = event["pull_request"].clone();
    mismatch_live["base"]["sha"] = json!(CI_REQUIRED_SHA);
    let failed = run_repository_policy_body(
        &ci,
        RepositoryPolicyCase {
            event_name: "pull_request",
            github_ref: "refs/pull/124/merge",
            repository: "owner/repo",
            repository_id: "12345",
            tested_sha: CI_REQUIRED_SHA,
            event: &event,
            live_pr: Some(&mismatch_live),
            gh_exit: 0,
            purpose_override: None,
        },
    );
    assert!(
        !failed.purpose.status.success(),
        "stale API base was accepted"
    );
    assert!(
        failed.policy.is_none(),
        "Cargo ran after stale purpose failure: {}",
        failed.calls
    );
    assert!(!failed.calls.contains("cargo "), "{}", failed.calls);

    let unavailable = run_repository_policy_body(
        &ci,
        RepositoryPolicyCase {
            event_name: "pull_request",
            github_ref: "refs/pull/124/merge",
            repository: "owner/repo",
            repository_id: "12345",
            tested_sha: CI_REQUIRED_SHA,
            event: &event,
            live_pr: Some(&event["pull_request"]),
            gh_exit: 23,
            purpose_override: None,
        },
    );
    assert!(
        !unavailable.purpose.status.success(),
        "API error was demoted to ordinary"
    );
    assert!(unavailable.policy.is_none());
    assert!(
        !unavailable.calls.contains("cargo "),
        "{}",
        unavailable.calls
    );

    let push_event = json!({"ref":"refs/heads/main","after":CI_REQUIRED_SHA,"repository":{"full_name":"owner/repo","id":12345}});
    let invalid_output = run_repository_policy_body(
        &ci,
        RepositoryPolicyCase {
            event_name: "push",
            github_ref: "refs/heads/main",
            repository: "owner/repo",
            repository_id: "12345",
            tested_sha: CI_REQUIRED_SHA,
            event: &push_event,
            live_pr: None,
            gh_exit: 0,
            purpose_override: Some("garbage"),
        },
    );
    assert!(invalid_output.purpose.status.success());
    assert!(invalid_output
        .policy
        .as_ref()
        .is_some_and(|output| !output.status.success()));
    assert!(
        !invalid_output.calls.contains("cargo "),
        "invalid output invoked Cargo: {}",
        invalid_output.calls
    );
}

#[cfg(unix)]
fn github_pr(number: u64, base_sha: &str, head_sha: &str, action: &str) -> Value {
    json!({"action":action,"number":number,"repository":{"full_name":"owner/repo","id":12345},
        "pull_request":{"number":number,"state":"open","draft":false,
            "user":{"id":41898282,"login":"github-actions[bot]","type":"Bot"},
            "base":{"ref":"main","sha":base_sha,"repo":{"full_name":"owner/repo","id":12345}},
            "head":{"ref":"release-please--branches--main--components--codebase-graph","sha":head_sha,"repo":{"full_name":"owner/repo","id":12345}},
            "labels":[{"name":"autorelease: pending"}]}})
}

#[cfg(unix)]
fn extract_ci_step<'a>(ci: &'a YamlValue, id: &str) -> &'a str {
    yaml_step_by_id(yaml_path(ci, &["jobs", "classify"]).unwrap(), id)
        .and_then(|step| yaml_path(step, &["run"]))
        .and_then(YamlValue::as_str)
        .unwrap()
}

#[cfg(unix)]
#[derive(Clone)]
struct ApiReply {
    request: &'static str,
    body: Vec<u8>,
    exit: i32,
}

#[cfg(unix)]
struct RequiredRun {
    output: Output,
    calls: String,
    summary: String,
}

#[cfg(unix)]
fn run_required_result(
    run: &str,
    results: &Value,
    decision: &Value,
    event_name: &str,
    event: &Value,
    github_ref: &str,
    replies: &[ApiReply],
) -> RequiredRun {
    let root = unique_temp_dir("ci_required_body").unwrap();
    let bin = root.join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(root.join("calls"), "").unwrap();
    let mut gh = String::from("#!/bin/bash\nset -euo pipefail\nprintf '%s\\n' \"$*\" >> \"$RUNNER_TEMP/calls\"\ncase \"$*\" in\n");
    for (index, reply) in replies.iter().enumerate() {
        let response = root.join(format!("api-{index}.json"));
        fs::write(&response, &reply.body).unwrap();
        gh.push_str(&format!(
            "  {:?}) cat \"{}\"; exit {} ;;\n",
            reply.request,
            response.display(),
            reply.exit
        ));
    }
    gh.push_str("  *) echo \"Unexpected GitHub request: $*\" >&2; exit 97 ;;\nesac\n");
    fs::write(bin.join("gh"), gh).unwrap();
    fs::set_permissions(bin.join("gh"), fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(root.join("event.json"), serde_json::to_vec(event).unwrap()).unwrap();
    fs::write(root.join("summary"), "").unwrap();
    let output = Command::new("bash")
        .arg("-c")
        .arg(run)
        .current_dir(&root)
        .env_clear()
        .env(
            "PATH",
            std::env::join_paths(
                std::iter::once(bin)
                    .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
            )
            .unwrap(),
        )
        .env("BASH_ENV", "")
        .env("RESULTS", results.to_string())
        .env("DECISION", decision.to_string())
        .env("GITHUB_EVENT_NAME", event_name)
        .env("GITHUB_REPOSITORY", "owner/repo")
        .env(
            "GITHUB_SHA",
            decision["run_sha"].as_str().unwrap_or(CI_REQUIRED_SHA),
        )
        .env("GITHUB_REF", github_ref)
        .env("GITHUB_EVENT_PATH", root.join("event.json"))
        .env("REPOSITORY_ID", "12345")
        .env("RUNNER_TEMP", &root)
        .env("GITHUB_STEP_SUMMARY", root.join("summary"))
        .env("GH_TOKEN", "fixture-token")
        .output()
        .unwrap();
    let calls = fs::read_to_string(root.join("calls")).unwrap_or_default();
    let summary = fs::read_to_string(root.join("summary")).unwrap_or_default();
    fs::remove_dir_all(root).unwrap();
    RequiredRun {
        output,
        calls,
        summary,
    }
}

#[test]
fn workflow_policy_retention_wiring_is_closed() {
    let ci = valid_ci_workflow();
    let native = valid_native_workflow();
    assert!(native_retention_policy_valid(&ci, &native));

    type CiMutation = (&'static str, Box<dyn Fn(&mut YamlValue)>);
    let mutations: Vec<CiMutation> = vec![
        (
            "selector-output-mapping",
            Box::new(|ci| {
                ci["jobs"]["native_retention"]["outputs"]["retain"] =
                    YamlValue::String("${{ steps.other.outputs.retain }}".into())
            }),
        ),
        (
            "native-prerequisite",
            Box::new(|ci| ci["jobs"]["native"]["needs"] = yaml_serde::from_str("[fmt]").unwrap()),
        ),
        (
            "upload-boolean-binding",
            Box::new(|ci| {
                ci["jobs"]["native"]["with"]["upload-artifact"] = YamlValue::String("true".into())
            }),
        ),
        (
            "source-sha-binding",
            Box::new(|ci| {
                ci["jobs"]["native"]["with"]["source-sha"] =
                    YamlValue::String("${{ github.event.pull_request.head.sha }}".into())
            }),
        ),
        (
            "artifact-retention-days",
            Box::new(|ci| {
                ci["jobs"]["native"]["with"]["artifact-retention-days"] =
                    YamlValue::Number(3.into())
            }),
        ),
        (
            "required-dependency",
            Box::new(|ci| {
                ci["jobs"]["required"]["needs"]
                    .as_sequence_mut()
                    .unwrap()
                    .retain(|need| need.as_str() != Some("native_retention"))
            }),
        ),
        (
            "selector-skips-native",
            Box::new(|ci| {
                ci["jobs"]["native"]["if"] =
                    YamlValue::String("needs.native_retention.outputs.retain == 'true'".into())
            }),
        ),
        (
            "selector-extra-permission",
            Box::new(|ci| {
                ci["jobs"]["native_retention"]["permissions"]["contents"] =
                    YamlValue::String("write".into())
            }),
        ),
        (
            "selector-checkout-action",
            Box::new(|ci| {
                ci["jobs"]["native_retention"]["steps"]
                    .as_sequence_mut()
                    .unwrap()
                    .push(yaml_serde::from_str("uses: actions/checkout@v6").unwrap())
            }),
        ),
        (
            "selector-step-condition",
            Box::new(|ci| {
                ci["jobs"]["native_retention"]["steps"][0]["if"] =
                    YamlValue::String("always()".into())
            }),
        ),
        (
            "selector-step-environment",
            Box::new(|ci| {
                ci["jobs"]["native_retention"]["steps"][0]["env"]["GITHUB_REF"] =
                    YamlValue::String("main".into())
            }),
        ),
    ];
    for (label, mutate) in mutations {
        let mut changed = ci.clone();
        mutate(&mut changed);
        assert!(
            !native_retention_policy_valid(&changed, &native),
            "accepted retention wiring mutation {label}"
        );
    }

    let mut selector_without_decision = ci.clone();
    selector_without_decision["jobs"]["native_retention"]["steps"] =
        YamlValue::Sequence(Vec::new());
    assert!(!native_retention_policy_valid(
        &selector_without_decision,
        &native
    ));
    let mut extra_step_env = ci.clone();
    extra_step_env["jobs"]["native_retention"]["steps"][0]["env"]["GITHUB_REF"] =
        YamlValue::String("refs/heads/main".into());
    assert!(!native_retention_policy_valid(&extra_step_env, &native));
    let mut no_tests_on_native = native.clone();
    no_tests_on_native["jobs"]["native"]["needs"] = YamlValue::Sequence(Vec::new());
    let mut issues = Vec::new();
    check_workflow_policy(
        &ci,
        &no_tests_on_native,
        &yaml_serde::from_str(&valid_release_workflow_text()).unwrap(),
        &mut issues,
    );
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("native-test-gate")),
        "native test gate mutation escaped policy: {issues:?}"
    );

    let native_mutations: Vec<CiMutation> = vec![
        (
            "upload-not-boolean",
            Box::new(|native| {
                native["on"]["workflow_call"]["inputs"]["upload-artifact"]["type"] =
                    YamlValue::String("string".into())
            }),
        ),
        (
            "upload-guard",
            Box::new(|native| {
                native["jobs"]["native"]["steps"]
                    .as_sequence_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|step| {
                        step.get("name").and_then(YamlValue::as_str)
                            == Some("Upload internal artifact")
                    })
                    .unwrap()["if"] = YamlValue::String("always()".into())
            }),
        ),
        (
            "upload-path",
            Box::new(|native| {
                native["jobs"]["native"]["steps"]
                    .as_sequence_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|step| {
                        step.get("name").and_then(YamlValue::as_str)
                            == Some("Upload internal artifact")
                    })
                    .unwrap()["with"]["path"] = YamlValue::String(".".into())
            }),
        ),
        (
            "upload-target-name",
            Box::new(|native| {
                native["jobs"]["native"]["steps"]
                    .as_sequence_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|step| {
                        step.get("name").and_then(YamlValue::as_str)
                            == Some("Upload internal artifact")
                    })
                    .unwrap()["with"]["name"] = YamlValue::String("shared".into())
            }),
        ),
        (
            "missing-files-policy",
            Box::new(|native| {
                native["jobs"]["native"]["steps"]
                    .as_sequence_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|step| {
                        step.get("name").and_then(YamlValue::as_str)
                            == Some("Upload internal artifact")
                    })
                    .unwrap()["with"]["if-no-files-found"] = YamlValue::String("warn".into())
            }),
        ),
        (
            "retention-input-binding",
            Box::new(|native| {
                native["jobs"]["native"]["steps"]
                    .as_sequence_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|step| {
                        step.get("name").and_then(YamlValue::as_str)
                            == Some("Upload internal artifact")
                    })
                    .unwrap()["with"]["retention-days"] = YamlValue::String("3".into())
            }),
        ),
    ];
    for (label, mutate) in native_mutations {
        let mut changed = native.clone();
        mutate(&mut changed);
        assert!(
            !native_retention_policy_valid(&ci, &changed),
            "accepted reusable native workflow mutation {label}"
        );
    }

    let mut required_body = ci.clone();
    required_body["jobs"]["required"]["steps"][0]["run"] = YamlValue::String("echo success".into());
    assert!(!native_retention_policy_valid(&required_body, &native));
    let mut absent_required_key = ci;
    absent_required_key["jobs"]["required"]["needs"]
        .as_sequence_mut()
        .unwrap()
        .retain(|need| need.as_str() != Some("native_retention"));
    assert!(!native_retention_policy_valid(
        &absent_required_key,
        &native
    ));
}

#[cfg(unix)]
#[test]
fn native_retention_actual_body_is_cod107_only() {
    let ci = valid_ci_workflow();
    let script = native_retention_step(&ci);
    let repository = "rabii-chaarani/codebaseGraph";
    let mut positives = 0;
    let push = json!({"ref":"refs/heads/main"});
    assert_retention_result(
        script,
        "push",
        "refs/heads/main",
        &serde_json::to_vec(&push).unwrap(),
        true,
    );
    positives += 1;
    for action in ["opened", "synchronize", "reopened", "edited"] {
        for base in ["cod103-stack/cod-56", "main"] {
            let event =
                retention_pr_event(action, "cod103-stack/cod-107", base, repository, repository);
            assert_retention_result(
                script,
                "pull_request",
                "refs/pull/107/merge",
                &serde_json::to_vec(&event).unwrap(),
                true,
            );
            positives += 1;
        }
    }
    assert_eq!(positives, 9);

    let mut negatives: Vec<(&str, &str, Value)> = Vec::new();
    for (label, git_ref) in [
        ("non-main push", "refs/heads/cod103-stack/cod-107"),
        ("tag push", "refs/tags/v4.0.5"),
        ("case-variant main push", "refs/heads/Main"),
    ] {
        negatives.push((label, "push", json!({"ref":git_ref})));
    }
    for head in [
        "cod103-stack/cod-105",
        "cod103-stack/cod-106",
        "cod103-stack/cod-56",
        "cod103-stack/cod-108",
        "cod103-stack/cod-110",
        "main",
        "cod103-stack/cod-107-extra",
        "cod103-stack/cod-107/child",
        "COD103-stack/cod-107",
    ] {
        negatives.push((
            "disallowed head",
            "pull_request",
            retention_pr_event("opened", head, "main", repository, repository),
        ));
    }
    for base in [
        "staging/platform-abstraction",
        "cod103-stack/cod-105",
        "cod103-stack/cod-106",
        "cod103-stack/cod-107",
        "cod103-stack/cod-108",
        "unknown",
        "Main",
    ] {
        negatives.push((
            "disallowed base",
            "pull_request",
            retention_pr_event(
                "opened",
                "cod103-stack/cod-107",
                base,
                repository,
                repository,
            ),
        ));
    }
    for action in ["closed", "labeled", "ready_for_review"] {
        negatives.push((
            "disallowed action",
            "pull_request",
            retention_pr_event(
                action,
                "cod103-stack/cod-107",
                "main",
                repository,
                repository,
            ),
        ));
    }
    let mut different_head = retention_pr_event(
        "opened",
        "cod103-stack/cod-107",
        "main",
        repository,
        repository,
    );
    different_head["pull_request"]["head"]["repo"]["full_name"] = json!("fork-owner/codebaseGraph");
    negatives.push(("fork head repository", "pull_request", different_head));
    let mut different_base = retention_pr_event(
        "opened",
        "cod103-stack/cod-107",
        "main",
        repository,
        repository,
    );
    different_base["pull_request"]["base"]["repo"]["full_name"] = json!("someone/codebaseGraph");
    negatives.push(("different base repository", "pull_request", different_base));
    let mut missing_head_repo = retention_pr_event(
        "opened",
        "cod103-stack/cod-107",
        "main",
        repository,
        repository,
    );
    missing_head_repo["pull_request"]["head"]["repo"] = Value::Null;
    negatives.push(("missing head repository", "pull_request", missing_head_repo));
    let mut missing_base = retention_pr_event(
        "opened",
        "cod103-stack/cod-107",
        "main",
        repository,
        repository,
    );
    missing_base["pull_request"]["base"]
        .as_object_mut()
        .unwrap()
        .remove("ref");
    negatives.push(("missing base ref", "pull_request", missing_base));
    let mut missing_action = retention_pr_event(
        "opened",
        "cod103-stack/cod-107",
        "main",
        repository,
        repository,
    );
    missing_action.as_object_mut().unwrap().remove("action");
    negatives.push(("missing action", "pull_request", missing_action));
    for event_name in [
        "pull_request_target",
        "workflow_run",
        "workflow_dispatch",
        "schedule",
        "unknown",
    ] {
        negatives.push(("unknown event", event_name, json!({"action":"opened","pull_request":{"head":{"ref":"cod103-stack/cod-107","repo":{"full_name":repository}},"base":{"ref":"main","repo":{"full_name":repository}}}})));
    }
    for (label, event_name, payload) in &negatives {
        let git_ref = if *event_name == "push" {
            payload["ref"].as_str().unwrap_or("refs/heads/main")
        } else {
            "refs/pull/107/merge"
        };
        assert_retention_result(
            script,
            event_name,
            git_ref,
            &serde_json::to_vec(payload).unwrap(),
            false,
        );
        assert!(!label.is_empty());
    }

    let semantic_mutants = [
        (
            "missing same-repository guard",
            script.replace(
                concat!(
                    ".pull_request.head.repo.full_name == $repository and\n",
                    "     .pull_request.base.repo.full_name == $repository and\n",
                    "     ",
                ),
                "",
            ),
            retention_pr_event(
                "opened",
                "cod103-stack/cod-107",
                "main",
                "fork-owner/codebaseGraph",
                repository,
            ),
        ),
        (
            "broadened base guard",
            script.replace(
                concat!(
                    "(.pull_request.base.ref == \"cod103-stack/cod-56\" or\n",
                    "      .pull_request.base.ref == \"main\")",
                ),
                "true",
            ),
            retention_pr_event(
                "opened",
                "cod103-stack/cod-107",
                "cod103-stack/cod-108",
                repository,
                repository,
            ),
        ),
        (
            "case-folded head guard",
            script.replace(
                ".pull_request.head.ref == \"cod103-stack/cod-107\"",
                "(.pull_request.head.ref | ascii_downcase) == \"cod103-stack/cod-107\"",
            ),
            retention_pr_event(
                "opened",
                "COD103-stack/cod-107",
                "main",
                repository,
                repository,
            ),
        ),
    ];
    for (label, mutant, event) in semantic_mutants {
        assert_ne!(
            mutant, script,
            "mutation did not alter selector for {label}"
        );
        let (output, value) = run_native_retention_script(
            &mutant,
            NativeRetentionInput {
                event_name: Some("pull_request"),
                git_ref: Some("refs/pull/107/merge"),
                repository: Some(repository),
                event_json: Some(&serde_json::to_vec(&event).unwrap()),
                missing_event_file: false,
                missing_event_path: false,
                missing_output: false,
                output_path_is_directory: false,
            },
        );
        assert!(
            output.status.success(),
            "mutant failed before the oracle for {label}"
        );
        assert_eq!(
            value, "retain=true\n",
            "negative fixture did not kill semantic mutant {label}"
        );
    }

    let wrong_runner_ref = json!({"ref":"refs/heads/main"});
    assert_retention_result(
        script,
        "push",
        "refs/heads/CODE-107",
        &serde_json::to_vec(&wrong_runner_ref).unwrap(),
        false,
    );
    for (payload, name) in [
        (b"{".as_slice(), "malformed JSON"),
        (b"[]", "array event"),
        (b"null", "null event"),
        (b"{} {}", "multiple JSON values"),
    ] {
        let (output, result) = run_native_retention_script(
            script,
            NativeRetentionInput {
                event_name: Some("push"),
                git_ref: Some("refs/heads/main"),
                repository: Some(repository),
                event_json: Some(payload),
                missing_event_file: false,
                missing_event_path: false,
                missing_output: false,
                output_path_is_directory: false,
            },
        );
        assert!(!output.status.success(), "accepted {name}");
        assert!(result.is_empty(), "wrote output for {name}: {result:?}");
    }
    for (
        event_name,
        git_ref,
        repo,
        payload,
        missing_event_file,
        missing_event_path,
        missing_output,
        output_path_is_directory,
        label,
    ) in [
        (
            None,
            Some("refs/heads/main"),
            Some(repository),
            Some(br#"{"ref":"refs/heads/main"}"#.as_slice()),
            false,
            false,
            false,
            false,
            "missing event name",
        ),
        (
            Some("push"),
            None,
            Some(repository),
            Some(br#"{"ref":"refs/heads/main"}"#.as_slice()),
            false,
            false,
            false,
            false,
            "missing runner ref",
        ),
        (
            Some("push"),
            Some("refs/heads/main"),
            None,
            Some(br#"{"ref":"refs/heads/main"}"#.as_slice()),
            false,
            false,
            false,
            false,
            "missing repository",
        ),
        (
            Some("push"),
            Some("refs/heads/main"),
            Some(repository),
            Some(br#"{"ref":"refs/heads/main"}"#.as_slice()),
            true,
            false,
            false,
            false,
            "missing event file",
        ),
        (
            Some("push"),
            Some("refs/heads/main"),
            Some(repository),
            Some(br#"{"ref":"refs/heads/main"}"#.as_slice()),
            false,
            true,
            false,
            false,
            "missing event path input",
        ),
        (
            Some("push"),
            Some("refs/heads/main"),
            Some(repository),
            Some(br#"{"ref":"refs/heads/main"}"#.as_slice()),
            false,
            false,
            true,
            false,
            "missing output input",
        ),
        (
            Some("push"),
            Some("refs/heads/main"),
            Some(repository),
            Some(br#"{"ref":"refs/heads/main"}"#.as_slice()),
            false,
            false,
            false,
            true,
            "output path failure",
        ),
    ] {
        let (output, result) = run_native_retention_script(
            script,
            NativeRetentionInput {
                event_name,
                git_ref,
                repository: repo,
                event_json: payload,
                missing_event_file,
                missing_event_path,
                missing_output,
                output_path_is_directory,
            },
        );
        assert!(!output.status.success(), "accepted {label}");
        assert!(result.is_empty(), "wrote output for {label}: {result:?}");
    }
}

#[cfg(unix)]
#[test]
fn native_retention_invalid_input_cannot_succeed() {
    let script = native_retention_step(&valid_ci_workflow()).to_string();
    let repository = "rabii-chaarani/codebaseGraph";
    for (payload, label) in [
        (b"{".as_slice(), "malformed JSON"),
        (b"[]", "array event"),
        (b"null", "null event"),
        (b"{} {}", "multiple JSON values"),
    ] {
        let (output, result) = run_native_retention_script(
            &script,
            NativeRetentionInput {
                event_name: Some("push"),
                git_ref: Some("refs/heads/main"),
                repository: Some(repository),
                event_json: Some(payload),
                missing_event_file: false,
                missing_event_path: false,
                missing_output: false,
                output_path_is_directory: false,
            },
        );
        assert!(!output.status.success(), "accepted {label}");
        assert!(result.is_empty(), "wrote output for {label}: {result:?}");
    }
}

#[cfg(unix)]
#[test]
fn ci_identity_body_executes_trusted_release_pr_and_fails_closed() {
    let ci = valid_ci_workflow();
    let script = extract_ci_step(&ci, "identity");
    let base = CI_REQUIRED_BASE;
    let head = CI_REQUIRED_SHA;
    let event = github_pr(124, base, head, "labeled");
    let event_text = event.to_string();
    let live = event["pull_request"].to_string();
    let main = json!({"ref":"refs/heads/main","object":{"type":"commit","sha":base}}).to_string();
    let requests = [
        ("api repos/owner/repo/pulls/124", live.as_str(), 0),
        ("api repos/owner/repo/git/ref/heads/main", main.as_str(), 0),
    ];
    let accepted = run_ci_step(
        script,
        &[("GITHUB_EVENT_JSON", event_text.as_str())],
        &[],
        &requests,
        &[],
        None,
    );
    assert!(
        accepted.output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&accepted.output.stdout),
        String::from_utf8_lossy(&accepted.output.stderr)
    );
    assert_eq!(
        accepted.calls.lines().collect::<Vec<_>>(),
        [
            "gh api repos/owner/repo/pulls/124",
            "gh api repos/owner/repo/git/ref/heads/main"
        ],
        "calls={} stderr={}",
        accepted.calls,
        String::from_utf8_lossy(&accepted.output.stderr)
    );
    let outputs = String::from_utf8(
        accepted
            .stdout_files
            .iter()
            .find(|(path, _)| path == "output")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    assert!(outputs.contains("candidate=true\n"), "{outputs}");
    assert!(outputs.contains(&format!("base_sha={base}\n")), "{outputs}");
    assert!(outputs.contains(&format!("head_sha={head}\n")), "{outputs}");
    let decision_bytes = &accepted
        .stdout_files
        .iter()
        .find(|(path, _)| path == "cod108/decision.json")
        .unwrap()
        .1;
    let decision: Value = serde_json::from_slice(decision_bytes).unwrap();
    assert_eq!(decision["schema_version"], 1);
    assert_eq!(decision["mode"], "full");
    assert_eq!(decision["reason_code"], "eligibility-pending");
    assert_eq!(decision["repository_id"], "12345");
    assert_eq!(decision["pr_number"], 124);

    for mutation in [
        "draft", "creator", "label", "head_sha", "base_sha", "repo_id", "action",
    ] {
        let mut changed = serde_json::from_str::<Value>(&live).unwrap();
        match mutation {
            "draft" => changed["draft"] = json!(true),
            "creator" => changed["user"]["id"] = json!(17),
            "label" => changed["labels"] = json!([]),
            "head_sha" => changed["head"]["sha"] = json!(CI_REQUIRED_BASE),
            "base_sha" => changed["base"]["sha"] = json!(CI_REQUIRED_SHA),
            "repo_id" => changed["head"]["repo"]["id"] = json!(77),
            "action" => changed["state"] = json!("closed"),
            _ => unreachable!(),
        }
        let changed_text = changed.to_string();
        let changed_requests = [(requests[0].0, changed_text.as_str(), 0), requests[1]];
        let rejected = run_ci_step(
            script,
            &[("GITHUB_EVENT_JSON", event_text.as_str())],
            &[],
            &changed_requests,
            &[],
            None,
        );
        assert!(
            rejected.output.status.success(),
            "untrusted {mutation} should select full: {}",
            String::from_utf8_lossy(&rejected.output.stderr)
        );
        let output = String::from_utf8(
            rejected
                .stdout_files
                .iter()
                .find(|(path, _)| path == "output")
                .unwrap()
                .1
                .clone(),
        )
        .unwrap();
        assert!(
            output.contains("candidate=false\n"),
            "accepted {mutation}: {output}"
        );
        assert!(
            output.contains("base_sha=") && output.contains("head_sha="),
            "{output}"
        );
    }

    let no_replies = run_ci_step(
        script,
        &[("GITHUB_EVENT_JSON", event_text.as_str())],
        &[],
        &[],
        &[],
        None,
    );
    assert!(
        no_replies.output.status.success(),
        "identity API failure must select full: {}",
        String::from_utf8_lossy(&no_replies.output.stderr)
    );
    let failed_output = String::from_utf8(
        no_replies
            .stdout_files
            .iter()
            .find(|(path, _)| path == "output")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    assert!(
        failed_output.contains("candidate=false\n"),
        "{failed_output}"
    );
    let bad_event = event.to_string().replace("owner/repo", "fork/repo");
    let rejected = run_ci_step(
        script,
        &[("GITHUB_EVENT_JSON", bad_event.as_str())],
        &[],
        &[],
        &[],
        None,
    );
    assert!(!rejected.output.status.success());
    assert!(
        rejected.calls.is_empty(),
        "repository identity failure must precede API calls: {}",
        rejected.calls
    );
}

#[cfg(unix)]
#[test]
fn ci_decision_body_executes_protected_classifier_and_falls_back_full() {
    let ci = valid_ci_workflow();
    let script = extract_ci_step(&ci, "decision");
    let base = CI_REQUIRED_BASE;
    let head = CI_REQUIRED_SHA;
    let initial = json!({
        "schema_version": 1, "mode": "full", "reason_code": "eligibility-pending",
        "base_sha": base, "head_sha": head, "repository": "owner/repo",
        "repository_id": "12345", "event_name": "pull_request", "run_sha": head,
        "pr_number": 124, "positive_metadata": false
    })
    .to_string();
    let core = json!({"schema_version":1,"mode":"lightweight","reason_code":"metadata-only-version-bump","base_sha":base,"head_sha":head}).to_string();
    let git_fetch = "protocol.file.allow=never";
    let workspace_ci = "ci-mode";
    let success = run_ci_step(
        script,
        &[
            ("CANDIDATE", "true"),
            ("TRUSTED_BASE_OUTCOME", "success"),
            ("OBJECT_STORE_OUTCOME", "success"),
        ],
        &[
            ("cod108/decision.json", initial.as_bytes()),
            (
                "workspace/trusted-base/crates/xtask/src/ci.rs",
                b"trusted code",
            ),
        ],
        &[],
        &[(git_fetch, "", 0)],
        Some((workspace_ci, &core, 0)),
    );
    assert!(
        success.output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&success.output.stdout),
        String::from_utf8_lossy(&success.output.stderr)
    );
    assert_eq!(
        success.calls.lines().count(),
        2,
        "calls={} stderr={}",
        success.calls,
        String::from_utf8_lossy(&success.output.stderr)
    );
    let git_calls: Vec<&str> = success
        .calls
        .lines()
        .filter(|line| line.starts_with("git "))
        .collect();
    let cargo_calls: Vec<&str> = success
        .calls
        .lines()
        .filter(|line| line.starts_with("cargo "))
        .collect();
    assert_eq!(git_calls.len(), 1, "{}", success.calls);
    assert_eq!(cargo_calls.len(), 1, "{}", success.calls);
    let object_store = git_calls[0].split_whitespace().nth(2).unwrap();
    assert_eq!(
        git_calls[0],
        format!("git -C {object_store} -c protocol.file.allow=never fetch --no-tags --no-recurse-submodules https://github.com/owner/repo.git {head}")
    );
    let trusted_root = object_store
        .strip_suffix("/git-objects")
        .unwrap()
        .to_string()
        + "/trusted-base";
    assert_eq!(
        cargo_calls[0],
        format!("cargo cwd={trusted_root} argv=run -p xtask --locked -- ci-mode --repo {object_store} --base-sha {base} --head-sha {head}")
    );
    let output = String::from_utf8(
        success
            .stdout_files
            .iter()
            .find(|(p, _)| p == "output")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    assert!(
        output.contains("mode=lightweight\n"),
        "{output}; calls={}; stderr={}",
        success.calls,
        String::from_utf8_lossy(&success.output.stderr)
    );
    let summary = String::from_utf8(
        success
            .stdout_files
            .iter()
            .find(|(p, _)| p == "summary")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    assert!(summary.contains("CI mode: lightweight"), "{summary}");
    let final_decision: Value = serde_json::from_slice(
        &success
            .stdout_files
            .iter()
            .find(|(p, _)| p == "cod108/decision.json")
            .unwrap()
            .1,
    )
    .unwrap();
    assert_eq!(final_decision["positive_metadata"], true);
    assert_eq!(final_decision["base_sha"], base);
    assert_eq!(final_decision["head_sha"], head);

    for (label, base_outcome, object_outcome, git_cases, cargo_case) in [
        ("B checkout failed", "failure", "success", Vec::new(), None),
        (
            "H fetch failed",
            "success",
            "success",
            vec![(git_fetch, "failed", 1)],
            None,
        ),
    ] {
        let fallback = run_ci_step(
            script,
            &[
                ("CANDIDATE", "true"),
                ("TRUSTED_BASE_OUTCOME", base_outcome),
                ("OBJECT_STORE_OUTCOME", object_outcome),
            ],
            &[
                ("cod108/decision.json", initial.as_bytes()),
                (
                    "workspace/trusted-base/crates/xtask/src/ci.rs",
                    b"trusted code",
                ),
            ],
            &[],
            &git_cases,
            cargo_case,
        );
        assert!(
            fallback.output.status.success(),
            "{label}: {}{}",
            String::from_utf8_lossy(&fallback.output.stdout),
            String::from_utf8_lossy(&fallback.output.stderr)
        );
        assert!(
            !fallback.calls.contains("cargo "),
            "{label} must not invoke compiler/helper: {}",
            fallback.calls
        );
        let final_decision: Value = serde_json::from_slice(
            &fallback
                .stdout_files
                .iter()
                .find(|(p, _)| p == "cod108/decision.json")
                .unwrap()
                .1,
        )
        .unwrap();
        assert_eq!(final_decision["mode"], "full", "{label}");
        assert_eq!(final_decision["positive_metadata"], false, "{label}");
        assert_eq!(final_decision["base_sha"], base, "{label}");
        assert_eq!(final_decision["head_sha"], head, "{label}");
    }

    let invalid_core = json!({"schema_version":1,"mode":"lightweight","reason_code":"lightweight","base_sha":base,"head_sha":head}).to_string();
    let invalid = run_ci_step(
        script,
        &[
            ("CANDIDATE", "true"),
            ("TRUSTED_BASE_OUTCOME", "success"),
            ("OBJECT_STORE_OUTCOME", "success"),
        ],
        &[
            ("cod108/decision.json", initial.as_bytes()),
            (
                "workspace/trusted-base/crates/xtask/src/ci.rs",
                b"trusted code",
            ),
        ],
        &[],
        &[(git_fetch, "", 0)],
        Some((workspace_ci, &invalid_core, 0)),
    );
    assert!(
        invalid.output.status.success(),
        "invalid helper output must fall back: {}",
        String::from_utf8_lossy(&invalid.output.stderr)
    );
    let final_decision: Value = serde_json::from_slice(
        &invalid
            .stdout_files
            .iter()
            .find(|(p, _)| p == "cod108/decision.json")
            .unwrap()
            .1,
    )
    .unwrap();
    assert_eq!(final_decision["mode"], "full");
    assert_eq!(final_decision["reason_code"], "classifier-invalid-output");
    assert!(!final_decision["positive_metadata"].as_bool().unwrap());
}

#[cfg(unix)]
fn required_body(ci: &YamlValue) -> &str {
    let job = yaml_path(ci, &["jobs", "required"]).unwrap();
    yaml_step_by_name(job, "Require current mode and mandatory jobs")
        .and_then(|step| yaml_path(step, &["run"]))
        .and_then(YamlValue::as_str)
        .unwrap()
}

#[cfg(unix)]
fn required_decision(mode: &str, base: &str, head: &str, positive_metadata: bool) -> Value {
    json!({
        "schema_version":1,
        "mode":mode,
        "reason_code":if positive_metadata {"metadata-only-version-bump"} else {"changed-path-set"},
        "base_sha":base,
        "head_sha":head,
        "repository":"owner/repo",
        "repository_id":"12345",
        "event_name":"pull_request",
        "run_sha":CI_REQUIRED_RUN_SHA,
        "pr_number":124,
        "positive_metadata":positive_metadata
    })
}

#[cfg(unix)]
fn required_results(mode: &str) -> Value {
    let heavy = if mode == "full" { "success" } else { "skipped" };
    json!({
        "classify":{"result":"success"},
        "fmt":{"result":"success"},
        "supply-chain":{"result":"success"},
        "repository-policy":{"result":"success"},
        "clippy":{"result":heavy},
        "publish-dry-run":{"result":heavy},
        "native":{"result":heavy},
        "native_retention":{"result":"success"}
    })
}

#[cfg(unix)]
fn required_pr_event(base: &str, head: &str, action: &str) -> Value {
    json!({
        "action":action,
        "number":124,
        "repository":{"full_name":"owner/repo","id":12345},
        "pull_request":{
            "number":124,
            "state":"open",
            "draft":false,
            "user":{"id":41898282,"login":"github-actions[bot]","type":"Bot"},
            "base":{"ref":"main","sha":base,"repo":{"full_name":"owner/repo","id":12345}},
            "head":{"ref":"release-please--branches--main--components--codebase-graph","sha":head,"repo":{"full_name":"owner/repo","id":12345}},
            "labels":[{"name":"autorelease: pending"}]
        }
    })
}

#[cfg(unix)]
fn required_pr_api(base: &str, head: &str, state: &str, action: &str) -> (Value, Value) {
    let event = required_pr_event(base, head, action);
    let mut pr = event["pull_request"].clone();
    pr["base"]["sha"] = json!(base);
    pr["head"]["sha"] = json!(head);
    pr["state"] = json!(state);
    (
        pr,
        json!({"ref":"refs/heads/main","object":{"type":"commit","sha":base}}),
    )
}

#[cfg(unix)]
#[test]
fn required_executes_current_full_and_lightweight_bodies_with_eight_exact_results() {
    let ci = valid_ci_workflow();
    let run = required_body(&ci);
    let base = CI_REQUIRED_BASE;
    let head = CI_REQUIRED_SHA;
    let (pr, main) = required_pr_api(base, head, "open", "labeled");
    let event = required_pr_event(base, head, "labeled");
    let replies = [
        ApiReply {
            request: "api repos/owner/repo/pulls/124",
            body: serde_json::to_vec(&pr).unwrap(),
            exit: 0,
        },
        ApiReply {
            request: "api repos/owner/repo/git/ref/heads/main",
            body: serde_json::to_vec(&main).unwrap(),
            exit: 0,
        },
    ];
    let full_decision = required_decision("full", base, head, false);
    let full = run_required_result(
        run,
        &required_results("full"),
        &full_decision,
        "pull_request",
        &event,
        "refs/pull/124/merge",
        &replies,
    );
    assert!(
        full.output.status.success(),
        "full: {}{}",
        String::from_utf8_lossy(&full.output.stdout),
        String::from_utf8_lossy(&full.output.stderr)
    );
    assert_eq!(
        full.calls.lines().collect::<Vec<_>>(),
        [
            "api repos/owner/repo/pulls/124",
            "api repos/owner/repo/git/ref/heads/main"
        ]
    );
    assert!(
        full.summary.contains("Required CI: full"),
        "{}",
        full.summary
    );
    assert!(
        full.summary.contains("Intentional skips:"),
        "{}",
        full.summary
    );

    let light_decision = required_decision("lightweight", base, head, true);
    let mut trusted_pr = pr.clone();
    trusted_pr["base"]["ref"] = json!("main");
    trusted_pr["base"]["repo"]["full_name"] = json!("owner/repo");
    trusted_pr["head"]["ref"] = json!("release-please--branches--main--components--codebase-graph");
    trusted_pr["head"]["repo"]["full_name"] = json!("owner/repo");
    trusted_pr["labels"] = json!([{"name":"autorelease: pending"}]);
    let light_replies = [
        ApiReply {
            request: "api repos/owner/repo/pulls/124",
            body: serde_json::to_vec(&trusted_pr).unwrap(),
            exit: 0,
        },
        ApiReply {
            request: "api repos/owner/repo/git/ref/heads/main",
            body: serde_json::to_vec(&main).unwrap(),
            exit: 0,
        },
    ];
    let light_event = required_pr_event(base, head, "labeled");
    let light = run_required_result(
        run,
        &required_results("lightweight"),
        &light_decision,
        "pull_request",
        &light_event,
        "refs/pull/124/merge",
        &light_replies,
    );
    assert!(
        light.output.status.success(),
        "lightweight: {}{}",
        String::from_utf8_lossy(&light.output.stdout),
        String::from_utf8_lossy(&light.output.stderr)
    );
    assert_eq!(
        light.calls.lines().collect::<Vec<_>>(),
        [
            "api repos/owner/repo/pulls/124",
            "api repos/owner/repo/git/ref/heads/main"
        ]
    );
    assert!(
        light.summary.contains("Required CI: lightweight"),
        "{}",
        light.summary
    );
    assert!(
        light
            .summary
            .contains("Intentional skips: clippy, native, publish-dry-run"),
        "{}",
        light.summary
    );
}

#[cfg(unix)]
#[test]
fn required_accepts_main_push_only_in_full_mode_and_rejects_stale_full_pr() {
    let ci = valid_ci_workflow();
    let run = required_body(&ci);
    let base = CI_REQUIRED_BASE;
    let head = CI_REQUIRED_SHA;
    let push = json!({"before":base,"after":head,"ref":"refs/heads/main","repository":{"full_name":"owner/repo","id":12345}});
    let full = required_decision("full", base, head, false);
    let mut full = full;
    full["event_name"] = json!("push");
    full["run_sha"] = json!(head);
    full["pr_number"] = json!(0);
    let success = run_required_result(
        run,
        &required_results("full"),
        &full,
        "push",
        &push,
        "refs/heads/main",
        &[],
    );
    assert!(
        success.output.status.success(),
        "main push full must succeed: stdout={} stderr={} calls={}",
        String::from_utf8_lossy(&success.output.stdout),
        String::from_utf8_lossy(&success.output.stderr),
        success.calls
    );
    assert!(
        success.calls.is_empty(),
        "push must not call PR APIs: {}",
        success.calls
    );
    assert!(
        success.summary.contains("Required CI: full"),
        "{}",
        success.summary
    );

    let event = required_pr_event(base, head, "synchronize");
    let (mut live, main) = required_pr_api(base, head, "open", "synchronize");
    live["head"]["sha"] = json!(CI_REQUIRED_BASE);
    let live_text = live.to_string();
    let main_text = main.to_string();
    let replies = [
        ApiReply {
            request: "api repos/owner/repo/pulls/124",
            body: live_text.into_bytes(),
            exit: 0,
        },
        ApiReply {
            request: "api repos/owner/repo/git/ref/heads/main",
            body: main_text.into_bytes(),
            exit: 0,
        },
    ];
    let stale = run_required_result(
        run,
        &required_results("full"),
        &required_decision("full", base, head, false),
        "pull_request",
        &event,
        "refs/pull/124/merge",
        &replies,
    );
    assert!(
        !stale.output.status.success(),
        "full mode must fail when final current PR SHA differs from tested SHA"
    );
    assert_eq!(stale.calls.lines().count(), 2, "{}", stale.calls);
}

#[cfg(unix)]
#[test]
fn required_rejects_malformed_decision_schema_and_selector_output() {
    let ci = valid_ci_workflow();
    let run = required_body(&ci);
    let base = CI_REQUIRED_BASE;
    let head = CI_REQUIRED_SHA;
    let event = required_pr_event(base, head, "synchronize");
    let (live, main) = required_pr_api(base, head, "open", "synchronize");
    let replies = [
        ApiReply {
            request: "api repos/owner/repo/pulls/124",
            body: serde_json::to_vec(&live).unwrap(),
            exit: 0,
        },
        ApiReply {
            request: "api repos/owner/repo/git/ref/heads/main",
            body: serde_json::to_vec(&main).unwrap(),
            exit: 0,
        },
    ];
    for decision in [
        Value::Null,
        json!({"schema_version":2}),
        json!({"schema_version":1,"mode":"unknown"}),
    ] {
        let result = run_required_result(
            run,
            &required_results("full"),
            &decision,
            "pull_request",
            &event,
            "refs/pull/124/merge",
            &replies,
        );
        assert!(
            !result.output.status.success(),
            "accepted malformed selector: {decision}"
        );
    }
    let light = required_decision("lightweight", base, head, true);
    let mut invalid_reason = light.clone();
    invalid_reason["reason_code"] = json!("lightweight");
    assert!(!run_required_result(
        run,
        &required_results("lightweight"),
        &invalid_reason,
        "pull_request",
        &event,
        "refs/pull/124/merge",
        &replies
    )
    .output
    .status
    .success());
}

#[cfg(unix)]
#[test]
fn required_rejects_missing_malformed_or_wrong_mode_results_and_stale_identity() {
    let ci = valid_ci_workflow();
    let run = required_body(&ci);
    let base = CI_REQUIRED_BASE;
    let head = CI_REQUIRED_SHA;
    let event = required_pr_event(base, head, "synchronize");
    let (pr, main) = required_pr_api(base, head, "open", "synchronize");
    let replies = [
        ApiReply {
            request: "api repos/owner/repo/pulls/124",
            body: serde_json::to_vec(&pr).unwrap(),
            exit: 0,
        },
        ApiReply {
            request: "api repos/owner/repo/git/ref/heads/main",
            body: serde_json::to_vec(&main).unwrap(),
            exit: 0,
        },
    ];
    let full_decision = required_decision("full", base, head, false);
    let valid = required_results("full");
    let pass = run_required_result(
        run,
        &valid,
        &full_decision,
        "pull_request",
        &event,
        "refs/pull/124/merge",
        &replies,
    );
    assert!(
        pass.output.status.success(),
        "{}",
        String::from_utf8_lossy(&pass.output.stderr)
    );

    for absent in ["classify", "repository-policy", "native_retention"] {
        let mut results = valid.clone();
        results.as_object_mut().unwrap().remove(absent);
        let rejected = run_required_result(
            run,
            &results,
            &full_decision,
            "pull_request",
            &event,
            "refs/pull/124/merge",
            &replies,
        );
        assert!(
            !rejected.output.status.success(),
            "accepted missing result {absent}: {}",
            String::from_utf8_lossy(&rejected.output.stderr)
        );
    }
    for (job, state) in [
        ("classify", "skipped"),
        ("fmt", "cancelled"),
        ("supply-chain", "failure"),
        ("repository-policy", "skipped"),
        ("native_retention", "failure"),
        ("clippy", "skipped"),
        ("native", "cancelled"),
    ] {
        let mut results = valid.clone();
        results[job]["result"] = json!(state);
        let rejected = run_required_result(
            run,
            &results,
            &full_decision,
            "pull_request",
            &event,
            "refs/pull/124/merge",
            &replies,
        );
        assert!(
            !rejected.output.status.success(),
            "accepted {job}={state}: {}",
            String::from_utf8_lossy(&rejected.output.stderr)
        );
    }
    let mut extra = valid.clone();
    extra["unexpected"] = json!({"result":"success"});
    assert!(!run_required_result(
        run,
        &extra,
        &full_decision,
        "pull_request",
        &event,
        "refs/pull/124/merge",
        &replies
    )
    .output
    .status
    .success());

    let light = required_decision("lightweight", base, head, true);
    for (job, state) in [
        ("clippy", "success"),
        ("publish-dry-run", "failure"),
        ("native", "cancelled"),
    ] {
        let mut results = required_results("lightweight");
        results[job]["result"] = json!(state);
        assert!(
            !run_required_result(
                run,
                &results,
                &light,
                "pull_request",
                &event,
                "refs/pull/124/merge",
                &replies
            )
            .output
            .status
            .success(),
            "accepted unexpected {job}={state}"
        );
    }
    for mutation in ["draft", "creator", "label", "head", "base"] {
        let mut changed = pr.clone();
        match mutation {
            "draft" => changed["draft"] = json!(true),
            "creator" => changed["user"]["id"] = json!(123),
            "label" => changed["labels"] = json!([]),
            "head" => changed["head"]["sha"] = json!(CI_REQUIRED_BASE),
            "base" => changed["base"]["sha"] = json!(CI_REQUIRED_SHA),
            _ => unreachable!(),
        }
        let changed_replies = [
            ApiReply {
                request: "api repos/owner/repo/pulls/124",
                body: serde_json::to_vec(&changed).unwrap(),
                exit: 0,
            },
            replies[1].clone(),
        ];
        assert!(
            !run_required_result(
                run,
                &required_results("lightweight"),
                &light,
                "pull_request",
                &event,
                "refs/pull/124/merge",
                &changed_replies
            )
            .output
            .status
            .success(),
            "accepted stale/mutated {mutation}"
        );
    }
    let unavailable = [ApiReply {
        request: "api repos/owner/repo/pulls/124",
        body: b"{}".to_vec(),
        exit: 1,
    }];
    assert!(!run_required_result(
        run,
        &valid,
        &full_decision,
        "pull_request",
        &event,
        "refs/pull/124/merge",
        &unavailable
    )
    .output
    .status
    .success());
}

fn valid_ci_workflow() -> YamlValue {
    yaml_serde::from_str(include_str!("../../../../.github/workflows/ci.yml")).unwrap()
}

#[test]
fn workflows_reject_removed_platform_targets() {
    for removed in ["linux-x86_64", "macos-x86_64"] {
        let mut ci = valid_ci_workflow();
        ci["jobs"]["native"]["strategy"]["matrix"]["include"]
            .as_sequence_mut()
            .unwrap()
            .push(yaml_serde::from_str(&format!("target: {removed}\nrun-tests: true")).unwrap());
        let mut issues = Vec::new();
        check_workflow_policy(
            &ci,
            &valid_native_workflow(),
            &yaml_serde::from_str(&valid_release_workflow_text()).unwrap(),
            &mut issues,
        );
        assert!(
            issues.iter().any(|s| s.contains("native-target-support")),
            "{issues:?}"
        );
    }
}

#[cfg(unix)]
#[test]
fn installer_rejects_removed_hosts_before_reading_archives_or_writing_destinations() {
    let root = unique_temp_dir("unsupported_installer_hosts").unwrap();
    let bin = root.join("bin");
    fs::create_dir(&bin).unwrap();
    let uname = bin.join("uname");
    let target = root.join("installed");
    let path = std::env::join_paths(
        std::iter::once(bin.clone())
            .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
    )
    .unwrap();
    let installer = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../release/install/install.sh");
    for system in ["Linux", "Darwin"] {
        fs::write(
            &uname,
            format!("#!/bin/sh\ncase \"$1\" in -s) echo {system} ;; -m) echo x86_64 ;; esac\n"),
        )
        .unwrap();
        set_executable(&uname).unwrap();
        let output = std::process::Command::new("bash")
            .arg(&installer)
            .arg("--bin-dir")
            .arg(&target)
            .arg("--dry-run")
            .env("PATH", &path)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("Supported platforms"));
        assert!(!target.exists());
    }
    fs::remove_dir_all(root).unwrap();
}

fn valid_native_workflow() -> YamlValue {
    yaml_serde::from_str(include_str!("../../../../.github/workflows/native.yml")).unwrap()
}

#[test]
fn native_test_failure_cannot_authorize_artifact_production() {
    for replacement in ["${{ always() }}", "${{ !inputs.run-tests }}"] {
        let mut native = valid_native_workflow();
        native["jobs"]["native"]["if"] = YamlValue::String(replacement.into());
        let mut issues = Vec::new();
        check_workflow_policy(
            &valid_ci_workflow(),
            &native,
            &yaml_serde::from_str(&valid_release_workflow_text()).unwrap(),
            &mut issues,
        );
        assert!(
            issues.iter().any(|i| i.contains("native-test-gate")),
            "{issues:?}"
        );
    }
}

fn valid_release_workflow_text() -> String {
    include_str!("../../../../.github/workflows/release.yml").to_string()
}

fn workflow_policy_issues_for_ci(ci: &YamlValue) -> Vec<String> {
    let mut issues = Vec::new();
    check_workflow_policy(
        ci,
        &valid_native_workflow(),
        &yaml_serde::from_str(&valid_release_workflow_text()).unwrap(),
        &mut issues,
    );
    issues
}

fn workflow_policy_issues(release_text: &str) -> Vec<String> {
    let release = yaml_serde::from_str(release_text).unwrap();
    let mut issues = Vec::new();
    check_workflow_policy(
        &valid_ci_workflow(),
        &valid_native_workflow(),
        &release,
        &mut issues,
    );
    issues
}

#[test]
fn ci_mode_policy_rejects_missing_selector_wiring_and_repository_gate_ownership() {
    let valid = valid_ci_workflow();
    type CiMutation = (&'static str, Box<dyn Fn(&mut YamlValue)>);
    let cases: Vec<CiMutation> = vec![
        (
            "missing selector",
            Box::new(|ci| {
                ci["jobs"]
                    .as_mapping_mut()
                    .unwrap()
                    .remove(YamlValue::String("classify".into()));
            }),
        ),
        (
            "unexpected event",
            Box::new(|ci| {
                ci["on"]["workflow_dispatch"] = yaml_serde::from_str("{}").unwrap();
            }),
        ),
        (
            "wrong protected checkout ref",
            Box::new(|ci| {
                ci["jobs"]["classify"]["steps"][1]["with"]["ref"] =
                    YamlValue::String("github.sha".into());
            }),
        ),
        (
            "head helper path",
            Box::new(|ci| {
                let step = ci["jobs"]["classify"]["steps"]
                    .as_sequence_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|step| step.get("id").and_then(YamlValue::as_str) == Some("decision"))
                    .unwrap();
                let run = step["run"].as_str().unwrap().replace(
                    "trusted-base/crates/xtask/src/ci.rs",
                    "git-objects/crates/xtask/src/ci.rs",
                );
                step["run"] = YamlValue::String(run);
            }),
        ),
        (
            "missing common policy gate",
            Box::new(|ci| {
                ci["jobs"]["required"]["needs"]
                    .as_sequence_mut()
                    .unwrap()
                    .retain(|need| need.as_str() != Some("repository-policy"));
            }),
        ),
        (
            "heavy job unconditional",
            Box::new(|ci| {
                ci["jobs"]["native"]["if"] = YamlValue::String("always()".into());
            }),
        ),
        (
            "decision output unbound",
            Box::new(|ci| {
                ci["jobs"]["classify"]["outputs"]["decision"] =
                    YamlValue::String("${{ steps.identity.outputs.decision }}".into());
            }),
        ),
        (
            "required skips results",
            Box::new(|ci| {
                ci["jobs"]["required"]["steps"][0]["run"] =
                    YamlValue::String("echo success".into());
            }),
        ),
    ];
    for (label, mutate) in cases {
        let mut changed = valid.clone();
        mutate(&mut changed);
        let issues = workflow_policy_issues_for_ci(&changed);
        assert!(!issues.is_empty(), "accepted {label}");
    }
    let missing_release_gate = workflow_policy_issues_for_ci(&valid);
    assert!(
        missing_release_gate.is_empty(),
        "actual consumer baseline rejected: {missing_release_gate:?}"
    );
    let mut without_gate = valid;
    without_gate["jobs"]["repository-policy"]["steps"]
        .as_sequence_mut()
        .unwrap()
        .retain(|step| {
            step.get("name").and_then(YamlValue::as_str) != Some("Check repository release policy")
        });
    let issues = workflow_policy_issues_for_ci(&without_gate);
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("repository-release-gate-missing")
                || issue.contains("repository-policy-job-invalid")),
        "missing repository gate not detected: {issues:?}"
    );
}

#[test]
fn workflow_policy_accepts_actual_repository_purpose_and_preflight_wiring() {
    let ci = valid_ci_workflow();
    let issues = workflow_policy_issues_for_ci(&ci);
    assert!(issues.is_empty(), "actual CI YAML rejected: {issues:?}");
    let release = yaml_serde::from_str::<YamlValue>(&valid_release_workflow_text()).unwrap();
    assert!(crate_preflight_policy_valid(&release));
}

#[test]
fn workflow_policy_rejects_mutated_purpose_and_preflight_consumers() {
    type CiMutation = (&'static str, Box<dyn Fn(&mut YamlValue)>);
    let ci_mutations: Vec<CiMutation> = vec![
        (
            "conditional common policy job",
            Box::new(|ci| {
                ci["jobs"]["repository-policy"]["if"] = YamlValue::String("always()".into())
            }),
        ),
        (
            "purpose output not used",
            Box::new(|ci| {
                ci["jobs"]["repository-policy"]["steps"][2]["env"]["RELEASE_CANDIDATE"] =
                    YamlValue::String("true".into())
            }),
        ),
        (
            "tested checkout sha not used",
            Box::new(|ci| {
                ci["jobs"]["repository-policy"]["steps"][1]["with"]["ref"] =
                    YamlValue::String("${{ steps.purpose.outputs.base_sha }}".into())
            }),
        ),
        (
            "credentials persist",
            Box::new(|ci| {
                ci["jobs"]["repository-policy"]["steps"][1]["with"]["persist-credentials"] =
                    YamlValue::Bool(true)
            }),
        ),
        (
            "candidate purpose invocation missing",
            Box::new(|ci| {
                let run = ci["jobs"]["repository-policy"]["steps"][2]["run"]
                    .as_str()
                    .unwrap()
                    .replace("true) args+=(--release-candidate) ;;", "true) ;; ");
                ci["jobs"]["repository-policy"]["steps"][2]["run"] = YamlValue::String(run);
            }),
        ),
        (
            "untrusted purpose demotes on identity failure",
            Box::new(|ci| {
                let run = ci["jobs"]["repository-policy"]["steps"][0]["run"].as_str().unwrap().replace("gh api \"repos/$GITHUB_REPOSITORY/pulls/$number\" > \"$current\"", "gh api \"repos/$GITHUB_REPOSITORY/pulls/$number\" > \"$current\" || candidate=false");
                ci["jobs"]["repository-policy"]["steps"][0]["run"] = YamlValue::String(run);
            }),
        ),
    ];
    for (label, mutate) in ci_mutations {
        let mut changed = valid_ci_workflow();
        mutate(&mut changed);
        let issues = workflow_policy_issues_for_ci(&changed);
        assert!(
            issues
                .iter()
                .any(|issue| issue.contains("repository-policy-job-invalid")),
            "accepted {label}: {issues:?}"
        );
    }
}

#[test]
fn native_dependencies_use_optional_caches_without_skipping_builds() {
    let action = include_str!("../../../../.github/actions/setup-native/action.yml");
    assert!(!action.contains("VCPKG_BINARY_SOURCES"));
    assert!(action.contains("vcpkg install"));
    let native = include_str!("../../../../.github/workflows/native.yml");
    let jobs = &yaml_serde::from_str::<YamlValue>(native).unwrap()["jobs"];
    let steps = jobs["tests"]["steps"].as_sequence().unwrap();
    assert_eq!(steps[0]["with"]["ref"].as_str(), Some("${{ github.sha }}"));
    let (tests, artifact) = native.split_once("  native:").unwrap();
    assert!(tests.contains("VCPKG_BINARY_SOURCES"));
    assert!(tests.contains("github.sha != inputs.source-sha"));
    assert!(!artifact.contains("vcpkg-binaries"));
    assert!(!artifact.contains("Swatinem/"));
    let cache = steps
        .iter()
        .find(|s| {
            s["uses"]
                .as_str()
                .is_some_and(|u| u.starts_with("Swatinem/rust-cache@"))
        })
        .unwrap();
    assert_eq!(cache["continue-on-error"].as_bool(), Some(true));
    assert_eq!(cache["with"]["cache-bin"].as_bool(), Some(false));
    assert_eq!(
        cache["with"]["cache-workspace-crates"].as_bool(),
        Some(false)
    );
    let key = cache["with"]["shared-key"].as_str().unwrap();
    for input in [
        "inputs.target",
        "native-key",
        "Cargo.lock",
        "Cargo.toml",
        "native-tests",
        "native.yml",
        "build.rs",
    ] {
        assert!(key.contains(input), "missing cache key input {input}");
    }
}

#[test]
fn workflow_policy_requires_main_as_the_only_integration_base() {
    let mut ci = valid_ci_workflow();
    let branches = &mut ci["on"]["pull_request"]["branches"];
    assert_eq!(
        *branches,
        yaml_serde::from_str::<YamlValue>("[main]").unwrap()
    );
    assert!(workflow_policy_issues_for_ci(&ci).is_empty());
}

#[test]
fn workflow_policy_rejects_restoring_child_ci() {
    let mut ci = valid_ci_workflow();
    ci["on"]["pull_request"]["branches"] = yaml_serde::from_str(
        "[main, staging/platform-abstraction, cod103-stack/cod-105, cod103-stack/cod-106, cod103-stack/cod-56, cod103-stack/cod-107, cod103-stack/cod-108]"
    ).unwrap();
    let issues = workflow_policy_issues_for_ci(&ci);
    for rule in ["workflow-trigger-invalid", "ci-mode-trigger-invalid"] {
        assert!(
            issues.iter().any(|issue| issue.contains(rule)),
            "{issues:?}"
        );
    }
}

#[test]
fn workflow_policy_rejects_unknown_stack_base_and_push_namespace() {
    for (event, branch) in [
        ("pull_request", "staging/*"),
        ("push", "staging/platform-abstraction"),
        ("pull_request", "cod103-stack/cod-110"),
        ("pull_request", "*"),
        ("push", "cod103-stack/cod-105"),
        ("push", "*"),
    ] {
        let mut ci = valid_ci_workflow();
        ci["on"][event]["branches"] = yaml_serde::from_str(&format!("- '{branch}'\n")).unwrap();
        let issues = workflow_policy_issues_for_ci(&ci);
        assert!(
            issues
                .iter()
                .any(|issue| issue.contains("workflow-trigger-invalid")),
            "accepted {event} branch {branch}: {issues:?}"
        );
    }
}

#[test]
fn workflow_policy_rejects_privileged_pr_event() {
    let mut ci = valid_ci_workflow();
    ci["on"]["pull_request_target"] = yaml_serde::from_str("branches: [main]").unwrap();
    let issues = workflow_policy_issues_for_ci(&ci);
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("workflow-privileged-pr-event")),
        "{issues:?}"
    );
}

#[test]
fn workflow_policy_rejects_unapproved_pull_request_activity() {
    let mut ci = valid_ci_workflow();
    ci["on"]["pull_request"]["types"] = yaml_serde::from_str("[opened, closed]").unwrap();
    let issues = workflow_policy_issues_for_ci(&ci);
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("workflow-trigger-invalid")),
        "{issues:?}"
    );
}

#[test]
fn workflow_policy_requires_ci_completion_release_trigger() {
    let issues = workflow_policy_issues(&valid_release_workflow_text());
    assert!(issues.is_empty(), "{issues:?}");
}

#[test]
fn workflow_policy_rejects_direct_release_push_trigger() {
    let broken = valid_release_workflow_text().replace(
        "  workflow_dispatch:",
        "  push: {branches: [main]}\n  workflow_dispatch:",
    );
    let issues = workflow_policy_issues(&broken);
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("release-direct-push-trigger")),
        "{issues:?}"
    );
}

#[test]
fn workflow_policy_rejects_missing_ci_success_guard() {
    let broken = valid_release_workflow_text().replace(
        "github.event.workflow_run.conclusion == 'success'",
        "github.event.workflow_run.conclusion != 'cancelled'",
    );
    let issues = workflow_policy_issues(&broken);
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("release-success-guard-missing")),
        "{issues:?}"
    );
}

#[test]
fn workflow_policy_rejects_github_sha_for_release_identity() {
    let broken = valid_release_workflow_text().replace(
        "${{ github.event.workflow_run.head_sha }}",
        "${{ github.sha }}",
    );
    let issues = workflow_policy_issues(&broken);
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("release-github-sha-forbidden")),
        "{issues:?}"
    );
}

#[test]
fn workflow_policy_rejects_missing_triggering_run_binding() {
    let broken = valid_release_workflow_text().replace(
        "${{ github.event.workflow_run.id || inputs.resume-ci-run }}",
        "${{ github.run_id }}",
    );
    let issues = workflow_policy_issues(&broken);
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("release-trigger-binding-missing")),
        "{issues:?}"
    );
}

#[test]
fn workflow_policy_rejects_unconditional_release_publication() {
    let broken = valid_release_workflow_text()
        .replace("skip-github-release: true", "skip-github-release: false");
    assert!(workflow_policy_issues(&broken)
        .iter()
        .any(|x| x.contains("release-publication-gate-missing")));
}

#[test]
fn workflow_policy_requires_publication_revalidation() {
    for (old, new) in [
        ("require-release: 'true'", "require-release: 'false'"),
        (
            "expected-sha: ${{ needs.release-target.outputs.source-sha }}",
            "expected-sha: unverified",
        ),
        (
            "ci-run-id: ${{ needs.release-target.outputs.ci-run-id }}",
            "ci-run-id: unverified",
        ),
    ] {
        let broken = valid_release_workflow_text().replace(old, new);
        assert!(
            workflow_policy_issues(&broken)
                .iter()
                .any(|x| x.contains("release-publication-revalidation-missing")),
            "{old}"
        );
    }
}

#[test]
fn workflow_policy_rejects_unvalidated_publishers() {
    for old in [
        "needs.validate-artifacts.result == 'success'",
        "needs.publish-release-assets.result == 'success'",
        "needs.release-target.outputs.automatic == 'true'",
    ] {
        let broken = valid_release_workflow_text().replace(old, "true");
        assert!(
            workflow_policy_issues(&broken)
                .iter()
                .any(|x| x.contains("release-publication-gate-missing")),
            "{old}"
        );
    }
}

#[test]
fn workflow_policy_rejects_release_queue_replacement() {
    let broken = valid_release_workflow_text().replace("queue: max", "queue: single");
    assert!(workflow_policy_issues(&broken)
        .iter()
        .any(|x| x.contains("release-concurrency-invalid")));
}

#[test]
fn workflow_policy_rejects_automatic_rebuild_recovery() {
    let broken = valid_release_workflow_text()
        .replace("\"$AUTOMATIC\" == 'false'", "\"$AUTOMATIC\" == 'true'");
    let issues = workflow_policy_issues(&broken);
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("release-automatic-rebuild")),
        "{issues:?}"
    );
}

#[test]
fn workflow_policy_rejects_missing_crate_publish_retry() {
    for (required, replacement) in [
        ("max_attempts=4", "max_attempts=1"),
        (
            "https://crates.io/api/v1/crates/$CRATE_NAME/$CRATE_VERSION",
            "https://example.invalid/crate",
        ),
    ] {
        let broken = valid_release_workflow_text().replace(required, replacement);
        let issues = workflow_policy_issues(&broken);
        assert!(
            issues
                .iter()
                .any(|issue| issue.contains("release-publish-retry-missing")),
            "{required}: {issues:?}"
        );
    }

    let broken = valid_release_workflow_text().replacen(
        "if version_is_published; then",
        "if false; then",
        1,
    );
    let issues = workflow_policy_issues(&broken);
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("release-publish-retry-missing")),
        "{issues:?}"
    );
}

#[test]
fn workflow_policy_rejects_missing_repository_release_gate() {
    let mut ci = valid_ci_workflow();
    let steps = ci["jobs"]["repository-policy"]["steps"]
        .as_sequence_mut()
        .unwrap();
    let original_steps = steps.len();
    steps.retain(|step| {
        step.get("name").and_then(YamlValue::as_str) != Some("Check repository release policy")
    });
    assert_eq!(
        steps.len() + 1,
        original_steps,
        "repository policy gate mutation did not apply"
    );
    let mut issues = Vec::new();
    check_workflow_policy(
        &ci,
        &valid_native_workflow(),
        &yaml_serde::from_str(&valid_release_workflow_text()).unwrap(),
        &mut issues,
    );
    assert!(
        issues.iter().any(|issue| {
            issue.contains(
                "repository-policy-job-invalid: the always-mandatory policy job must validate purpose, check out tested source, and run release-gate with its source identity.",
            )
        }),
        "missing current repository-policy rejection: {issues:?}"
    );
}

#[test]
fn workflow_policy_requires_protected_main_preflight_admission() {
    let release: YamlValue = yaml_serde::from_str(&valid_release_workflow_text()).unwrap();
    assert!(crate_preflight_policy_valid(&release));
    for (field, value) in [
        (
            "ref",
            YamlValue::String("${{ needs.release-target.outputs.source-sha }}".into()),
        ),
        ("fetch-depth", YamlValue::Number(1.into())),
    ] {
        let mut broken = release.clone();
        broken["jobs"]["crate-preflight"]["steps"][1]["with"][field] = value;
        assert!(
            !crate_preflight_policy_valid(&broken),
            "accepted checkout {field}"
        );
    }
    let run = release["jobs"]["crate-preflight"]["steps"][2]["run"]
        .as_str()
        .unwrap();
    for removed in [
        "git -C \"$GITHUB_WORKSPACE/selected-source\" merge-base --is-ancestor \"$SOURCE_SHA\" HEAD",
        "[[ \"$SOURCE_SHA\" =~ ^[0-9a-f]{40}$ ]]",
    ] {
        let mut broken = release.clone();
        broken["jobs"]["crate-preflight"]["steps"][2]["run"] = YamlValue::String(run.replace(removed, "true"));
        assert!(!crate_preflight_policy_valid(&broken), "accepted missing admission {removed}");
    }
}

#[test]
fn workflow_policy_rejects_missing_crate_size_gates() {
    let release = yaml_serde::from_str::<YamlValue>(&valid_release_workflow_text()).unwrap();
    let mut broken_release = release.clone();
    let preflight_run = broken_release["jobs"]["crate-preflight"]["steps"][2]["run"]
        .as_str()
        .unwrap()
        .replace(
            "release-package-preflight --source-dir \"$GITHUB_WORKSPACE/selected-source\"",
            "echo size unchecked",
        );
    assert_ne!(
        preflight_run, "echo size unchecked",
        "preflight command mutation did not apply"
    );
    broken_release["jobs"]["crate-preflight"]["steps"][2]["run"] = YamlValue::String(preflight_run);
    assert_ne!(
        broken_release, release,
        "crate preflight mutation did not apply"
    );
    let mut issues = Vec::new();
    check_workflow_policy(
        &valid_ci_workflow(),
        &valid_native_workflow(),
        &broken_release,
        &mut issues,
    );
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("release-crate-preflight-invalid")),
        "missing actual release-package-preflight invocation was accepted: {issues:?}"
    );

    let broken_ci: YamlValue = yaml_serde::from_str(
        "on:\n  pull_request: {branches: [main]}\n  push: {branches: [main]}\njobs:\n  native: {uses: './.github/workflows/native.yml'}\n  publish-dry-run:\n    steps: [{run: 'echo size unchecked'}]\n  required:\n    if: '${{ always() }}'\n    needs: [fmt, clippy, supply-chain, publish-dry-run, native]\n",
    )
    .unwrap();
    let release = yaml_serde::from_str(&valid_release_workflow_text()).unwrap();
    let mut issues = Vec::new();
    check_workflow_policy(&broken_ci, &valid_native_workflow(), &release, &mut issues);
    assert!(
        issues
            .iter()
            .any(|issue| issue.contains("crates-io-package-size-gate-missing")),
        "{issues:?}"
    );
}

#[test]
fn crate_size_validation_enforces_the_registry_limit() {
    assert!(validate_crate_size(CRATES_IO_PACKAGE_LIMIT_BYTES).is_ok());
    let error = validate_crate_size(CRATES_IO_PACKAGE_LIMIT_BYTES + 1).unwrap_err();
    assert!(error.contains("exceeding the crates.io limit"), "{error}");
}

#[test]
fn docs_python_gate_accepts_root_and_nested_helpers_in_both_modes() {
    if execute_gate_fixture_child() {
        return;
    }
    let root = release_gate_fixture();
    write_gate_fixture_file(&root, "docs/helper.py", "# documentation helper\n");
    write_gate_fixture_file(
        &root,
        "docs/qualification/reproduce.py",
        "# qualification helper\n",
    );
    for generated in [".git", "target", ".codebaseGraph", ".kwiki"] {
        write_gate_fixture_file(&root, &format!("{generated}/ignored.py"), "");
        write_gate_fixture_file(&root, &format!("docs/{generated}/ignored.py"), "");
    }

    let test_name = "tests::docs_python_gate_accepts_root_and_nested_helpers_in_both_modes";
    for production in [false, true] {
        run_gate_fixture_route(test_name, &root, production, true, &[], &[]);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn docs_python_gate_rejects_neighbors_root_tooling_and_workflow_python() {
    if execute_gate_fixture_child() {
        return;
    }
    let root = release_gate_fixture();
    write_gate_fixture_file(&root, "docs/allowed.py", "# optional local helper\n");
    write_gate_fixture_file(&root, "docs-extra/neighbor.py", "");
    write_gate_fixture_file(&root, "src/docs/neighbor.py", "");
    write_gate_fixture_file(&root, "root.py", "");
    write_gate_fixture_file(&root, "pyproject.toml", "");
    write_gate_fixture_file(&root, "requirements-dev.txt", "");
    write_gate_fixture_file(&root, "scripts/helper.py", "");
    write_gate_fixture_file(&root, "src/codebase_graph/helper.py", "");
    fs::remove_file(root.join("SECURITY.md")).unwrap();
    let ci_path = root.join(".github/workflows/ci.yml");
    let mut ci = fs::read_to_string(&ci_path).unwrap();
    ci.push_str("\n# python -m is not an approved workflow step\n");
    fs::write(ci_path, ci).unwrap();

    let test_name = "tests::docs_python_gate_rejects_neighbors_root_tooling_and_workflow_python";
    let expected = [
        "security-policy-missing".to_string(),
        "python-tooling-present: pyproject.toml".to_string(),
        "python-tooling-present: requirements-dev.txt".to_string(),
        "python-surface-present: scripts".to_string(),
        "python-surface-present: src/codebase_graph".to_string(),
        format!(
            "python-file-present: {}",
            Path::new("docs-extra").join("neighbor.py").display()
        ),
        format!(
            "python-file-present: {}",
            Path::new("src").join("docs").join("neighbor.py").display()
        ),
        "python-file-present: root.py".to_string(),
        format!(
            "python-file-present: {}",
            Path::new("scripts").join("helper.py").display()
        ),
        format!(
            "python-file-present: {}",
            Path::new("src")
                .join("codebase_graph")
                .join("helper.py")
                .display()
        ),
        "workflow-python-tooling-present: .github/workflows/ci.yml".to_string(),
    ];
    let docs_helper_path = Path::new("docs").join("allowed.py");
    let docs_helper_rejection = format!("python-file-present: {}", docs_helper_path.display());
    for production in [false, true] {
        run_gate_fixture_route(
            test_name,
            &root,
            production,
            false,
            &expected.iter().map(String::as_str).collect::<Vec<_>>(),
            &[docs_helper_rejection.as_str()],
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn docs_python_exception_rejects_component_aliases_and_symlinks() {
    if execute_gate_fixture_child() {
        return;
    }
    let aliases = release_gate_fixture();
    write_gate_fixture_file(&aliases, "docs/helper.py", "");
    assert!(is_docs_helper_path(&aliases, &aliases.join("docs/helper.py")).unwrap());
    for candidate in [
        aliases.join("docs/../docs/helper.py"),
        PathBuf::from("./docs/helper.py"),
        aliases.join("docs-extra/helper.py"),
        aliases.join("src/docs/helper.py"),
        aliases.parent().unwrap().join("outside/docs/helper.py"),
    ] {
        assert!(
            !is_docs_helper_path(&aliases, &candidate).unwrap(),
            "accepted alias {}",
            candidate.display()
        );
    }
    let missing = is_docs_helper_path(&aliases, &aliases.join("docs/missing.py")).unwrap_err();
    assert!(
        missing.contains("cannot inspect docs Python exception path"),
        "{missing}"
    );
    #[cfg(windows)]
    assert!(!is_docs_helper_path(&aliases, Path::new(r"C:\docs\helper.py")).unwrap());
    fs::remove_dir_all(&aliases).unwrap();

    let test_name = "tests::docs_python_exception_rejects_component_aliases_and_symlinks";

    let root = release_gate_fixture();
    let outside = unique_temp_dir("cod107_docs_link_target").unwrap();
    write_gate_fixture_file(&outside, "helper.py", "");
    if let Err(error) = symlink_file(&outside.join("helper.py"), &root.join("docs/linked.py")) {
        if symlink_privilege_unavailable(&error) {
            eprintln!(
                "Windows symlink privilege unavailable; symlink gate cases not executed: {error}"
            );
            fs::remove_dir_all(&root).unwrap();
            fs::remove_dir_all(&outside).unwrap();
            return;
        }
        panic!("could not create docs-to-outside symlink: {error}");
    }
    for production in [false, true] {
        run_gate_fixture_route(
            test_name,
            &root,
            production,
            false,
            &["docs Python exception rejects symlink path"],
            &[],
        );
    }
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&outside).unwrap();

    let root = release_gate_fixture();
    write_gate_fixture_file(&root, "docs/inside.py", "");
    let outside_link = root.join("outside/linked.py");
    fs::create_dir_all(outside_link.parent().unwrap()).unwrap();
    if let Err(error) = symlink_file(&root.join("docs/inside.py"), &outside_link) {
        if symlink_privilege_unavailable(&error) {
            eprintln!("Windows symlink privilege unavailable; remaining symlink gate cases not executed: {error}");
            fs::remove_dir_all(&root).unwrap();
            return;
        }
        panic!("could not create outside-to-docs symlink: {error}");
    }
    let outside_link_rejection = format!(
        "python-file-present: {}",
        Path::new("outside").join("linked.py").display()
    );
    for production in [false, true] {
        run_gate_fixture_route(
            test_name,
            &root,
            production,
            false,
            &[outside_link_rejection.as_str()],
            &[],
        );
    }
    fs::remove_dir_all(&root).unwrap();

    let root = release_gate_fixture();
    let outside = unique_temp_dir("cod107_docs_directory_target").unwrap();
    write_gate_fixture_file(&outside, "helper.py", "");
    fs::remove_dir_all(root.join("docs")).unwrap();
    if let Err(error) = symlink_dir(&outside, &root.join("docs")) {
        if symlink_privilege_unavailable(&error) {
            eprintln!("Windows symlink privilege unavailable; docs-directory symlink case not executed: {error}");
            fs::remove_dir_all(&root).unwrap();
            fs::remove_dir_all(&outside).unwrap();
            return;
        }
        panic!("could not create symlinked docs directory: {error}");
    }
    for production in [false, true] {
        run_gate_fixture_route(
            test_name,
            &root,
            production,
            false,
            &["docs Python exception rejects symlink path"],
            &[],
        );
    }
    fs::remove_dir_all(&root).unwrap();
    fs::remove_dir_all(&outside).unwrap();
}

#[test]
fn missing_and_unknown_subcommands_keep_distinct_diagnostics() {
    assert!(crate::commands::run(std::iter::empty())
        .unwrap_err()
        .starts_with("usage:"));
    for (command, error) in [
        ("missing", "unknown xtask command: missing"),
        (
            "verify-crate-size",
            "verify-crate-size requires a .crate path",
        ),
        ("smoke-artifact", "smoke-artifact requires a binary path"),
        (
            "verify-release-version",
            "verify-release-version requires a vX.Y.Z tag",
        ),
    ] {
        assert_eq!(
            crate::commands::run(std::iter::once(command.to_owned())).unwrap_err(),
            error
        );
    }
}
