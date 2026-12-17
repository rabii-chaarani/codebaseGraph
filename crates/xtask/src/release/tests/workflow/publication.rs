use super::*;

#[test]
fn immutable_release_uploads_before_publication_and_retries_without_writes() {
    let f = Fixture::new();
    assert_success(&f.execute_with_preflight(&publisher(), Some(valid_preflight_report()), &[]));
    let release: Value =
        serde_json::from_slice(&fs::read(f.root.join("release")).unwrap()).unwrap();
    assert_eq!(release["draft"], false);
    assert_eq!(release["immutable"], true);
    assert_eq!(
        fs::read_dir(f.root.join("assets")).unwrap().count(),
        crate::NATIVE_TARGETS.len() * 2
    );
    fs::write(f.root.join("calls"), "").unwrap();
    assert_success(&f.execute_with_preflight(&publisher(), Some(valid_preflight_report()), &[]));
    let calls = fs::read_to_string(f.root.join("calls")).unwrap();
    assert!(
        !calls.contains("--method POST")
            && !calls.contains("--method PATCH")
            && !calls.contains("release upload"),
        "{calls}"
    );
}

#[test]
fn native_publication_precedes_crate_upload_and_finalization() {
    let workflow: yaml_serde::Value = yaml_serde::from_str(include_str!(
        "../../../../../../.github/workflows/release.yml"
    ))
    .unwrap();
    let publish_assets_job = &workflow["jobs"]["publish-release-assets"];
    let assets_needs = publish_assets_job["needs"].as_sequence().unwrap();
    assert!(assets_needs
        .iter()
        .any(|job| job.as_str() == Some("crate-preflight")));

    let crate_job = &workflow["jobs"]["publish-crate"];
    let crate_needs = crate_job["needs"].as_sequence().unwrap();
    for dependency in [
        "release-target",
        "publish-release-assets",
        "crate-preflight",
    ] {
        assert!(crate_needs
            .iter()
            .any(|job| job.as_str() == Some(dependency)));
    }
    let crate_condition = crate_job["if"].as_str().unwrap();
    for clause in [
        "needs.release-target.result == 'success'",
        "needs.publish-release-assets.result == 'success'",
        "needs.crate-preflight.result == 'success'",
        "needs.release-target.outputs.automatic == 'true'",
        "needs.release-target.outputs.publish_assets == 'true'",
    ] {
        assert!(
            crate_condition.contains(clause),
            "missing crate gate: {clause}"
        );
    }

    let finalize_job = &workflow["jobs"]["finalize-release"];
    let finalize_needs = finalize_job["needs"].as_sequence().unwrap();
    for dependency in ["release-target", "publish-release-assets", "publish-crate"] {
        assert!(finalize_needs
            .iter()
            .any(|job| job.as_str() == Some(dependency)));
    }
    let finalize_condition = finalize_job["if"].as_str().unwrap();
    for clause in [
        "needs.release-target.result == 'success'",
        "needs.publish-release-assets.result == 'success'",
        "needs.publish-crate.result == 'success'",
        "needs.release-target.outputs.automatic == 'true'",
    ] {
        assert!(
            finalize_condition.contains(clause),
            "missing finalization gate: {clause}"
        );
    }

    let f = Fixture::new();
    let report = Some(valid_preflight_report());
    assert_success(&f.execute_with_preflight(&publisher(), report.clone(), &[]));
    let crate_output =
        f.execute_with_preflight(&crate_publisher(), report, &[("MOCK_CURL_MODE", "absent")]);
    assert_success(&crate_output);
    assert_success(&f.execute(&finalize_release(), &[]));
    assert!(f.root.join("finalized").is_file());

    let calls = f.process_calls();
    let native_upload = calls
        .iter()
        .position(|call| {
            call.program == "gh" && call.args.starts_with(&["release".into(), "upload".into()])
        })
        .unwrap();
    let native_publish = calls
        .iter()
        .position(|call| {
            call.program == "gh"
                && call
                    .args
                    .starts_with(&["api".into(), "--method".into(), "PATCH".into()])
        })
        .unwrap();
    let crate_upload = calls
        .iter()
        .position(|call| call.program == "cargo" && call.args == ["publish", "--locked"])
        .unwrap();
    let finalize = calls
        .iter()
        .rposition(|call| {
            call.program == "gh" && call.args.starts_with(&["pr".into(), "edit".into()])
        })
        .unwrap();
    assert!(
        native_upload < native_publish && native_publish < crate_upload && crate_upload < finalize
    );
}

#[test]
fn verified_release_survives_main_advancing_and_ignores_other_pending_releases() {
    let mut f = Fixture::new();
    let mut other = f.pulls[0][0].clone();
    other["number"] = json!(125);
    other["merge_commit_sha"] = json!(MAIN);
    f.pulls[0].as_array_mut().unwrap().push(other);
    assert_success(&f.execute(&guard(), &[]));
    assert!(f.output().contains("release-pr=124\n"));
    assert!(f.output().contains(&format!("source-sha={SHA}\n")));
}

#[test]
fn verified_release_rejects_failed_ci_and_untrusted_run_identity() {
    for (key, value) in [
        ("conclusion", json!("failure")),
        ("status", json!("in_progress")),
        ("event", json!("pull_request")),
        ("head_branch", json!("feature")),
        ("path", json!(".github/workflows/other.yml")),
        ("id", json!(43)),
        ("repository", json!({"full_name":"fork/repo"})),
    ] {
        let mut f = Fixture::new();
        f.run[key] = value;
        assert!(!f.execute(&guard(), &[]).status.success(), "{key}");
    }
}

#[test]
fn verified_release_rejects_untrusted_prs_and_removed_history() {
    for (path, value) in [
        ("/merge_commit_sha", json!(MAIN)),
        ("/merged_at", Value::Null),
        ("/base/ref", json!("other")),
        ("/base/repo/full_name", json!("fork/repo")),
        ("/head/repo/full_name", json!("fork/repo")),
        ("/head/ref", json!("feature")),
        ("/labels", json!([])),
    ] {
        let mut f = Fixture::new();
        *f.pulls[0][0].pointer_mut(path).unwrap() = value;
        assert!(!f.execute(&guard(), &[]).status.success(), "{path}");
    }
    let f = Fixture::new();
    assert!(!f
        .execute(&guard(), &[("MOCK_COMPARISON", "diverged")])
        .status
        .success());
    assert!(!f
        .execute(&guard(), &[("EXPECTED_SHA", MAIN)])
        .status
        .success());
}

#[test]
fn ordinary_commit_cannot_authorize_release_and_tagged_retry_still_can() {
    let mut f = Fixture::new();
    f.pulls = json!([[]]);
    assert!(!f.execute(&guard(), &[]).status.success());
    assert_success(&f.execute(&guard(), &[("REQUIRE_RELEASE", "false")]));
    assert!(f.output().contains("release-pr=\n"));
    let mut retry = Fixture::new();
    retry.pulls[0][0]["labels"] = json!([{"name":"autorelease: tagged"}]);
    assert_success(&retry.execute(&guard(), &[]));
}

#[test]
fn publisher_targets_original_sha_and_is_idempotent() {
    let f = Fixture::new();
    let script = step("publish-release-assets", "Create only the verified release");
    assert_success(&f.execute_with_preflight(&script, Some(valid_preflight_report()), &[]));
    let request: Value =
        serde_json::from_slice(&fs::read(f.root.join("request")).unwrap()).unwrap();
    assert_eq!(request["target_commitish"], SHA);
    assert_eq!(request["tag_name"], "v2.0.0");
    assert_eq!(request["draft"], true);
    let published: Value =
        serde_json::from_slice(&fs::read(f.root.join("publish-request")).unwrap()).unwrap();
    assert_eq!(published["make_latest"], "true");
    assert!(!f.root.join("injected").exists());
    fs::write(f.root.join("calls"), "").unwrap();
    assert_success(&f.execute_with_preflight(&script, Some(valid_preflight_report()), &[]));
    assert!(!fs::read_to_string(f.root.join("calls"))
        .unwrap()
        .contains("--method POST"));
}

#[test]
fn publisher_rejects_conflicting_tags_and_does_not_regress_latest() {
    let f = Fixture::new();
    let script = step("publish-release-assets", "Create only the verified release");
    let wrong = json!({"object":{"sha":MAIN,"type":"commit"}}).to_string();
    assert!(!f
        .execute_with_preflight(
            &script,
            Some(valid_preflight_report()),
            &[("MOCK_REF", &wrong)]
        )
        .status
        .success());
    assert!(!f.root.join("request").exists());
    assert_success(&f.execute_with_preflight(
        &script,
        Some(valid_preflight_report()),
        &[(
            "MOCK_RELEASES",
            r#"[[{"tag_name":"v3.0.0","draft":false,"prerelease":false}]]"#,
        )],
    ));
    let request: Value =
        serde_json::from_slice(&fs::read(f.root.join("publish-request")).unwrap()).unwrap();
    assert_eq!(request["make_latest"], "false");
}

#[test]
fn draft_partial_upload_resumes_and_latest_is_selected_at_publication() {
    let f = Fixture::new();
    f.seed_release(true, false);
    let asset = crate::NATIVE_TARGETS[0].archive_name("2.0.0");
    fs::write(f.root.join("assets").join(asset), b"partial old bytes").unwrap();
    assert_success(&f.execute_with_preflight(
        &publisher(),
        Some(valid_preflight_report()),
        &[(
            "MOCK_LATE_RELEASES",
            r#"[[{"tag_name":"v3.0.0","draft":false,"prerelease":false}]]"#,
        )],
    ));
    assert_eq!(f.release()["draft"], false);
    assert!(!f.calls().contains("--method POST"));
    let patch: Value =
        serde_json::from_slice(&fs::read(f.root.join("publish-request")).unwrap()).unwrap();
    assert_eq!(patch["make_latest"], "false");
}

#[test]
fn upload_or_remote_byte_failure_never_publishes() {
    let archive = crate::NATIVE_TARGETS[0].archive_name("2.0.0");
    let sidecar = format!("{archive}.sha256");
    for overrides in [
        vec![("MOCK_UPLOAD_FAIL", "true")],
        vec![("MOCK_CORRUPT", archive.as_str())],
        vec![("MOCK_CORRUPT", sidecar.as_str())],
    ] {
        let f = Fixture::new();
        assert!(!f
            .execute_with_preflight(&publisher(), Some(valid_preflight_report()), &overrides)
            .status
            .success());
        assert_eq!(f.release()["draft"], true);
        assert!(!f.calls().contains("--method PATCH"));
    }
}

#[test]
fn immutable_missing_or_mismatched_assets_fail_without_mutation() {
    for corrupt in [false, true] {
        for sidecar in [false, true] {
            let f = Fixture::new();
            f.seed_release(false, true);
            f.seed_assets();
            let name = crate::NATIVE_TARGETS[0].archive_name("2.0.0");
            let name = if sidecar {
                format!("{name}.sha256")
            } else {
                name
            };
            let path = f.root.join("assets").join(name);
            if corrupt {
                // Keep size unchanged: matching metadata alone must not hide corruption.
                let size = fs::metadata(&path).unwrap().len();
                fs::write(path, vec![b'x'; size as usize]).unwrap();
            } else {
                fs::remove_file(path).unwrap();
            }
            assert!(!f
                .execute_with_preflight(&publisher(), Some(valid_preflight_report()), &[])
                .status
                .success());
            f.assert_no_writes();
        }
    }
}

#[test]
fn accepted_writes_with_lost_responses_resume_without_replay() {
    for lost in ["MOCK_LOST_CREATE", "MOCK_LOST_PUBLISH"] {
        let f = Fixture::new();
        assert!(!f
            .execute_with_preflight(
                &publisher(),
                Some(valid_preflight_report()),
                &[(lost, "true")],
            )
            .status
            .success());
        let calls = f.calls();
        assert_eq!(
            calls
                .matches("--method POST repos/owner/repo/releases --input")
                .count(),
            1
        );
        if lost == "MOCK_LOST_CREATE" {
            assert_eq!(f.release()["draft"], true);
            assert!(!calls.contains("release upload"));
        } else {
            assert_eq!(f.release()["immutable"], true);
            assert_eq!(calls.matches("--method PATCH").count(), 1);
        }
        fs::write(f.root.join("calls"), "").unwrap();
        assert_success(&f.execute_with_preflight(
            &publisher(),
            Some(valid_preflight_report()),
            &[],
        ));
        assert!(!f.calls().contains("--method POST"));
        if lost == "MOCK_LOST_PUBLISH" {
            f.assert_no_writes();
        }
    }
}

#[test]
fn existing_tag_mode_remains_assets_only_for_draft_mutable_and_immutable_releases() {
    for (draft, immutable) in [(true, false), (false, false), (false, true)] {
        let f = Fixture::new();
        f.seed_release(draft, immutable);
        if immutable {
            f.seed_assets();
        }
        assert_success(&f.execute(&publisher(), &[("AUTOMATIC", "false")]));
        assert_eq!(f.release()["draft"], draft);
        assert!(!f.calls().contains("--method POST") && !f.calls().contains("--method PATCH"));
        if immutable {
            f.assert_no_writes();
        }
    }
    let f = Fixture::new();
    f.seed_release(false, true);
    assert!(!f
        .execute(&publisher(), &[("AUTOMATIC", "false")])
        .status
        .success());
    f.assert_no_writes();
    let f = Fixture::new();
    assert!(!f
        .execute(&publisher(), &[("AUTOMATIC", "false")])
        .status
        .success());
    f.assert_no_writes();
}

#[test]
fn published_mutable_partial_assets_can_resume_without_republishing() {
    let f = Fixture::new();
    f.seed_release(false, false);
    assert_success(&f.execute_with_preflight(&publisher(), Some(valid_preflight_report()), &[]));
    assert_eq!(f.release()["draft"], false);
    assert!(f.calls().contains("release upload"));
    assert!(!f.calls().contains("--method POST") && !f.calls().contains("--method PATCH"));
    fs::write(f.root.join("calls"), "").unwrap();
    assert_success(&f.execute_with_preflight(&publisher(), Some(valid_preflight_report()), &[]));
    f.assert_no_writes();
}

#[test]
fn publisher_rejects_identity_metadata_prerelease_and_ambiguous_drafts_before_writes() {
    for kind in ["pr", "metadata", "prerelease", "ambiguous"] {
        let f = Fixture::new();
        f.seed_release(true, false);
        let extra;
        let overrides = match kind {
            "pr" => vec![("VERIFIED_PR", "125")],
            "metadata" => {
                fs::write(
                    f.root.join("dist/metadata/release-metadata.json"),
                    json!({"source_sha":MAIN,"tag_name":"v2.0.0"}).to_string(),
                )
                .unwrap();
                vec![]
            }
            "prerelease" => {
                let mut release = f.release();
                release["prerelease"] = json!(true);
                fs::write(f.root.join("release"), release.to_string()).unwrap();
                vec![]
            }
            _ => {
                extra = json!([[f.release()]]).to_string();
                vec![("MOCK_RELEASES", extra.as_str())]
            }
        };
        assert!(
            !f.execute_with_preflight(&publisher(), Some(valid_preflight_report()), &overrides)
                .status
                .success(),
            "{kind}"
        );
        f.assert_no_writes();
    }
}

#[test]
fn proposal_reports_pending_release_then_proceeds_after_finalization() {
    let f = Fixture::new();
    let script = step(
        "release-please",
        "Verify current main CI and detect blocked proposals",
    );
    let blocked = f.execute(&script, &[]);
    assert!(!blocked.status.success());
    assert!(String::from_utf8_lossy(&blocked.stdout).contains("resume-ci-run"));
    let mut tagged = f.pulls.clone();
    tagged[0][0]["labels"] = json!([{"name":"autorelease: tagged"}]);
    assert_success(&f.execute(&script, &[("MOCK_PENDING_PULLS", &tagged.to_string())]));
    assert!(f.output().contains("ready=true"));
    assert_success(&f.execute(&script, &[("MOCK_PROPOSAL_RUNS", "[]")]));
    assert!(!f.output().contains("ready=true"));
}

#[test]
fn staged_assets_match_the_supported_native_targets() {
    let script = step("validate-artifacts", "Stage complete validated set");
    for complete in [true, false] {
        let f = Fixture::new();
        let native = f.root.join("dist/native");
        fs::create_dir_all(&native).unwrap();
        for target in crate::NATIVE_TARGETS {
            let archive = target.archive_name("2.0.0");
            fs::write(native.join(&archive), b"validated archive").unwrap();
            fs::write(native.join(format!("{archive}.sha256")), b"checksum").unwrap();
        }
        if !complete {
            let archive = crate::NATIVE_TARGETS[0].archive_name("2.0.0");
            fs::remove_file(native.join(format!("{archive}.sha256"))).unwrap();
        }
        fs::remove_dir_all(f.root.join("dist/release-assets")).unwrap();
        let output = f.execute(&format!("set -euo pipefail\n{script}"), &[]);
        assert_eq!(
            output.status.success(),
            complete,
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        if complete {
            assert_eq!(
                fs::read_dir(f.root.join("dist/release-assets"))
                    .unwrap()
                    .count(),
                crate::NATIVE_TARGETS.len() * 2
            );
        }
    }
}

#[test]
fn ci_run_recovery_dry_run_validates_without_authorizing_publication() {
    let f = Fixture::new();
    let script = step("release-target", "Resolve tag and source SHA");
    let inputs = [
        ("GITHUB_EVENT_NAME", "workflow_dispatch"),
        ("MANUAL_TAG", ""),
        ("MANUAL_SOURCE", "promote"),
        ("MANUAL_DRY_RUN", "true"),
        ("VERIFIED_SHA", SHA),
    ];
    assert_success(&f.execute(&script, &inputs));
    let output = f.output();
    assert!(output.contains("should-publish=true\n"));
    assert!(output.contains("automatic=true\n"));
    assert!(output.contains("publish_assets=false\n"));
    assert!(output.contains("ci-run-id=42\n"));
    assert!(!fs::read_to_string(f.root.join("calls"))
        .unwrap()
        .contains("--method POST"));
    let mut publishing = inputs;
    publishing[3] = ("MANUAL_DRY_RUN", "false");
    assert_success(&f.execute(&script, &publishing));
    assert!(f.output().contains("publish_assets=true\n"));
}

#[test]
fn recovery_requires_one_target_and_forbids_ci_run_rebuilds() {
    let f = Fixture::new();
    let script = step("release-target", "Validate recovery inputs");
    for (tag, run, source, allowed) in [
        ("", "", "promote", false),
        ("v2.0.0", "42", "promote", false),
        ("", "42", "rebuild-if-missing", false),
        ("", "42", "promote", true),
        ("v2.0.0", "", "rebuild-if-missing", true),
    ] {
        let result = f.execute(
            &script,
            &[
                ("GITHUB_EVENT_NAME", "workflow_dispatch"),
                ("MANUAL_TAG", tag),
                ("RESUME_CI_RUN", run),
                ("MANUAL_SOURCE", source),
            ],
        );
        assert_eq!(result.status.success(), allowed, "{tag}/{run}/{source}");
    }
}
