use super::*;

#[test]
fn crate_publish_checks_exact_version_without_repackaging_an_existing_version() {
    let f = Fixture::new();
    let output = f.execute_with_preflight(
        &crate_publisher(),
        Some(valid_preflight_report()),
        &[("MOCK_CURL_MODE", "present")],
    );
    assert_success(&output);
    let calls = f.process_calls();
    assert_eq!(calls.len(), 2, "{calls:?}");
    assert_eq!(calls[0].program, "git");
    assert_eq!(calls[0].args, ["rev-parse", "HEAD"]);
    assert_eq!(calls[0].cwd, f.root.display().to_string());
    assert_eq!(calls[1].program, "curl");
    assert_eq!(
        calls[1].args,
        [
            "--fail",
            "--silent",
            "--show-error",
            "--connect-timeout",
            "10",
            "--max-time",
            "30",
            "--user-agent",
            "codebaseGraph-release-workflow (https://github.com/owner/repo)",
            "https://crates.io/api/v1/crates/codebase-graph/2.0.0",
        ]
    );
    assert!(!calls.iter().any(|call| call.program == "cargo"));
    assert!(f.calls().is_empty());
    assert!(String::from_utf8_lossy(&output.stdout).contains("already published"));
}

#[test]
fn crate_publish_uses_only_normal_locked_publish_when_the_version_is_absent() {
    let f = Fixture::new();
    let output = f.execute_with_preflight(
        &crate_publisher(),
        Some(valid_preflight_report()),
        &[("MOCK_CURL_MODE", "absent")],
    );
    assert_success(&output);
    let calls = f.process_calls();
    assert_eq!(calls.len(), 3, "{calls:?}");
    assert_eq!(calls[0].program, "git");
    assert_eq!(calls[1].program, "curl");
    assert_eq!(calls[2].program, "cargo");
    assert_eq!(calls[2].args, ["publish", "--locked"]);
    assert!(calls.iter().all(|call| !call
        .args
        .iter()
        .any(|arg| arg.contains("dry-run") || arg == "package")));
    assert!(f.calls().is_empty());
}

#[test]
fn crate_publish_reconciles_a_lost_response_without_replaying_upload() {
    let f = Fixture::new();
    let output = f.execute_with_preflight(
        &crate_publisher(),
        Some(valid_preflight_report()),
        &[
            ("MOCK_CURL_MODE", "lost"),
            ("MOCK_CARGO_PUBLISH_STATUS", "23"),
        ],
    );
    assert_success(&output);
    let calls = f.process_calls();
    assert_eq!(
        calls.iter().filter(|call| call.program == "curl").count(),
        2
    );
    let cargo = calls
        .iter()
        .filter(|call| call.program == "cargo")
        .collect::<Vec<_>>();
    assert_eq!(cargo.len(), 1, "{calls:?}");
    assert_eq!(cargo[0].args, ["publish", "--locked"]);
    assert!(!calls.iter().any(|call| call.program == "sleep"));
    assert!(f.calls().is_empty());
}

#[test]
fn crate_publish_caps_retries_and_logs_backoff_without_waiting() {
    let f = Fixture::new();
    let output = f.execute_with_preflight(
        &crate_publisher(),
        Some(valid_preflight_report()),
        &[
            ("MOCK_CURL_MODE", "absent"),
            ("MOCK_CARGO_PUBLISH_STATUS", "23"),
        ],
    );
    assert_eq!(output.status.code(), Some(23));
    let calls = f.process_calls();
    assert_eq!(
        calls.iter().filter(|call| call.program == "cargo").count(),
        4
    );
    assert_eq!(
        calls.iter().filter(|call| call.program == "curl").count(),
        5
    );
    let sleeps = calls
        .iter()
        .filter(|call| call.program == "sleep")
        .map(|call| call.args[0].as_str())
        .collect::<Vec<_>>();
    assert_eq!(sleeps, ["15", "30", "45"]);
    assert!(f.calls().is_empty());
}

#[test]
fn crate_publish_rejects_changed_head_or_version_before_registry_or_upload() {
    for (name, overrides) in [
        ("changed HEAD", vec![("MOCK_GIT_HEAD", MAIN)]),
        ("changed crate version", vec![("CRATE_VERSION", "2.0.1")]),
    ] {
        let f = Fixture::new();
        let output = f.execute_with_preflight(
            &crate_publisher(),
            Some(valid_preflight_report()),
            &overrides,
        );
        assert!(!output.status.success(), "accepted {name}");
        let calls = f.process_calls();
        assert_eq!(calls.len(), 1, "{name}: {calls:?}");
        assert_eq!(calls[0].program, "git");
        assert!(f.calls().is_empty());
    }
}
