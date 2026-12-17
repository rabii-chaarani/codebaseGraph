use super::*;

#[test]
fn crate_preflight_executes_the_selected_source_helper_and_names_the_current_attempt() {
    let f = Fixture::new();
    let output = f.execute(&crate_preflight(), &[]);
    assert_success(&output);

    let calls = f.process_calls();
    assert_eq!(calls.len(), 3, "{calls:?}");
    assert_eq!(calls[0].program, "git");
    assert_eq!(calls[1].program, "git");
    assert_eq!(calls[2].program, "cargo");
    assert_eq!(calls[2].cwd, f.root.display().to_string());
    assert_eq!(
        calls[2].args,
        [
            "run",
            "--manifest-path",
            f.root
                .join("workflow-helper/crates/xtask/Cargo.toml")
                .to_str()
                .unwrap(),
            "--locked",
            "--",
            "release-package-preflight",
            "--source-dir",
            f.root.join("selected-source").to_str().unwrap(),
            "--source-sha",
            SHA,
            "--tag",
            "v2.0.0",
            "--output",
            f.root
                .join("crate-preflight-42-3/crate-preflight.json")
                .to_str()
                .unwrap(),
        ]
    );
    let report = f.root.join("crate-preflight-42-3/crate-preflight.json");
    assert!(report.is_file());
    assert!(!report.starts_with(f.root.join("selected-source")));
    assert_eq!(
        f.output(),
        "artifact-name=crate-preflight-42-3\nrun-id=42\nrun-attempt=3\n"
    );
    assert!(f.calls().is_empty());
}

#[test]
fn crate_preflight_admits_only_exact_main_history_before_package_execution() {
    for case in [
        "tip",
        "ancestor",
        "sibling",
        "missing",
        "malformed",
        "git-error",
    ] {
        let f = Fixture::new();
        let repo = f.root.join("selected-source");
        fs::create_dir_all(&repo).unwrap();
        let git = |args: &[&str]| {
            let output = Command::new(real_git())
                .arg("-C")
                .arg(&repo)
                .args(args)
                .env("GIT_AUTHOR_NAME", "Fixture")
                .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
                .env("GIT_COMMITTER_NAME", "Fixture")
                .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
                .output()
                .unwrap();
            assert_success(&output);
            String::from_utf8(output.stdout).unwrap().trim().to_string()
        };
        git(&["init", "-b", "main"]);
        git(&["commit", "--allow-empty", "-m", "base"]);
        let ancestor = git(&["rev-parse", "HEAD"]);
        git(&["commit", "--allow-empty", "-m", "tip"]);
        let tip = git(&["rev-parse", "HEAD"]);
        git(&["checkout", "--detach", &ancestor]);
        git(&["commit", "--allow-empty", "-m", "sibling"]);
        let sibling = git(&["rev-parse", "HEAD"]);
        git(&["checkout", "main"]);
        let source = match case {
            "ancestor" => ancestor.as_str(),
            "sibling" => sibling.as_str(),
            "missing" => SHA,
            "malformed" => "--help",
            _ => tip.as_str(),
        };
        let output = f.execute(
            &crate_preflight(),
            &[
                ("SOURCE_SHA", source),
                ("REAL_PREFLIGHT_GIT", "true"),
                (
                    "MOCK_GIT_ERROR",
                    if case == "git-error" { "true" } else { "false" },
                ),
            ],
        );
        let calls = f.process_calls();
        if matches!(case, "tip" | "ancestor") {
            assert_success(&output);
            assert_eq!(git(&["rev-parse", "HEAD"]), source);
            assert_eq!(
                calls.iter().filter(|call| call.program == "cargo").count(),
                1
            );
            assert!(f
                .root
                .join("crate-preflight-42-3/crate-preflight.json")
                .is_file());
        } else {
            assert!(!output.status.success(), "accepted {case}");
            assert_eq!(git(&["rev-parse", "HEAD"]), tip, "{case} changed checkout");
            assert!(
                calls.iter().all(|call| call.program != "cargo"),
                "{case}: {calls:?}"
            );
            assert!(
                !f.root.join("crate-preflight-42-3").exists(),
                "{case} created report directory"
            );
            assert!(f.output().is_empty(), "{case} emitted outputs");
        }
        assert!(f.calls().is_empty(), "{case} made a GitHub request");
    }
}

#[test]
fn crate_preflight_child_failures_never_emit_a_report_or_job_outputs() {
    for (failure, status) in [("dry-run", 41), ("size", 42)] {
        let f = Fixture::new();
        let output = f.execute(&crate_preflight(), &[("MOCK_PREFLIGHT_FAILURE", failure)]);
        assert_eq!(output.status.code(), Some(status), "{failure}");
        assert!(f.output().is_empty(), "{failure}: {}", f.output());
        assert!(
            !f.root
                .join("crate-preflight-42-3/crate-preflight.json")
                .exists(),
            "{failure} emitted a successful report"
        );
        let calls = f.process_calls();
        assert_eq!(calls.len(), 3, "{failure}: {calls:?}");
        assert_eq!(calls[2].program, "cargo");
        assert!(f.calls().is_empty());
    }
}

#[test]
fn crate_preflight_rejects_invalid_run_identity_before_launch() {
    for (name, variable, value) in [
        ("run id", "GITHUB_RUN_ID", "0"),
        ("run id", "GITHUB_RUN_ID", "not-a-run"),
        ("attempt", "GITHUB_RUN_ATTEMPT", "0"),
        ("attempt", "GITHUB_RUN_ATTEMPT", ""),
    ] {
        let f = Fixture::new();
        let output = f.execute(&crate_preflight(), &[(variable, value)]);
        assert!(!output.status.success(), "accepted invalid {name} {value}");
        assert!(f.output().is_empty());
        let calls = f.process_calls();
        assert!(
            calls.is_empty(),
            "invalid {name} {value} launched subprocesses: {calls:?}"
        );
        assert!(f.calls().is_empty());
    }
}

#[test]
fn publisher_rejects_unbound_preflight_before_any_github_request() {
    for failure in preflight_failures() {
        let f = Fixture::new();
        let output =
            f.execute_with_preflight(&publisher(), failure.report.clone(), &failure.overrides);
        assert!(
            !output.status.success(),
            "accepted invalid preflight: {}",
            failure.name
        );
        assert!(f.calls().is_empty(), "{}: {}", failure.name, f.calls());
        assert!(f.process_calls().is_empty(), "{}", failure.name);
        assert!(!f.root.join("release").exists(), "{}", failure.name);
        assert!(f.assets_snapshot().is_empty(), "{}", failure.name);
    }
}

#[test]
fn crate_upload_rejects_unbound_preflight_before_registry_or_cargo_calls() {
    for failure in preflight_failures() {
        let f = Fixture::new();
        let output = f.execute_with_preflight(
            &crate_publisher(),
            failure.report.clone(),
            &failure.overrides,
        );
        assert!(
            !output.status.success(),
            "accepted invalid preflight: {}",
            failure.name
        );
        assert!(
            f.process_calls().is_empty(),
            "{}: {:?}",
            failure.name,
            f.process_calls()
        );
        assert!(f.calls().is_empty(), "{}: {}", failure.name, f.calls());
    }
}

#[test]
fn publisher_accepts_a_successful_prior_attempt_from_the_current_run() {
    let f = Fixture::new();
    let output = f.execute_with_preflight(
        &publisher(),
        Some(valid_preflight_report()),
        &[
            ("PREFLIGHT_ATTEMPT", "2"),
            ("PREFLIGHT_ARTIFACT", "crate-preflight-42-2"),
        ],
    );
    assert_success(&output);
    assert!(f.calls().contains("release upload"));
}
