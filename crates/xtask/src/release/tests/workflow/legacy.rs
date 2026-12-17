use super::*;

#[test]
fn existing_tag_resolver_accepts_historical_lightweight_and_annotated_ancestors() {
    let annotated = json!({"object":{"type":"tag","sha":TAG_OBJECT}}).to_string();
    for (ref_value, main, comparison, annotation) in [
        (resolver_ref(SHA), SHA, "identical", false),
        (resolver_ref(SHA), NEXT_MAIN, "ahead", false),
        (annotated, NEXT_MAIN, "ahead", true),
    ] {
        let f = Fixture::new();
        let mut overrides = vec![
            ("MOCK_REF", ref_value.as_str()),
            ("MOCK_MAIN", main),
            ("MOCK_COMPARISON", comparison),
        ];
        if annotation {
            overrides.extend([
                ("MOCK_ANNOTATED_OBJECT", TAG_OBJECT),
                ("MOCK_ANNOTATED_TARGET", SHA),
            ]);
        }
        let output = f.resolve(&overrides);
        assert_success(&output);
        let outputs = f.output();
        assert!(outputs.contains("should-publish=true\n"), "{outputs}");
        assert!(outputs.contains("automatic=false\n"), "{outputs}");
        assert!(outputs.contains("publish_assets=true\n"), "{outputs}");
        assert!(
            outputs.contains(&format!("source-sha={SHA}\n")),
            "{outputs}"
        );
        assert!(outputs.contains("ci-run-id=\n"), "{outputs}");
        let calls = f.calls();
        assert!(
            calls.contains(&format!(
                "api repos/owner/repo/compare/{SHA}...{main} --jq .status"
            )),
            "{calls}"
        );
        assert_eq!(
            calls
                .lines()
                .filter(|call| *call == "api repos/owner/repo/git/ref/tags/v2.0.0")
                .count(),
            1,
            "{calls}"
        );
        f.assert_no_writes();
    }
}

#[test]
fn existing_tag_resolver_rejects_nonancestors_and_bad_identity_before_authorizing() {
    for comparison in ["behind", "diverged", "", "unknown-status"] {
        let f = Fixture::new();
        let ref_value = resolver_ref(SHA);
        let output = f.resolve(&[
            ("MOCK_REF", ref_value.as_str()),
            ("MOCK_COMPARISON", comparison),
        ]);
        assert_resolver_rejected(&f, &output);
        assert!(f.calls().contains(&format!(
            "api repos/owner/repo/compare/{SHA}...{MAIN} --jq .status"
        )));
    }

    let malformed_source = resolver_ref("not-a-full-source-sha");
    for (ref_value, extra) in [
        ("null".to_owned(), vec![]),
        (malformed_source, vec![]),
        ("not-json".to_owned(), vec![]),
        (resolver_ref(SHA), vec![("MOCK_TAG_FAIL", "true")]),
    ] {
        let f = Fixture::new();
        let output = f.resolve(
            &[("MOCK_REF", ref_value.as_str())]
                .into_iter()
                .chain(extra)
                .collect::<Vec<_>>(),
        );
        assert_resolver_rejected(&f, &output);
        assert!(!f.calls().contains("git/ref/heads/main"));
    }

    let annotated = json!({"object":{"type":"tag","sha":TAG_OBJECT}}).to_string();
    for extra in [
        vec![("MOCK_ANNOTATION_FAIL", "true")],
        vec![("MOCK_ANNOTATED_TARGET", "malformed-target")],
    ] {
        let f = Fixture::new();
        let output = f.resolve(
            &[
                ("MOCK_REF", annotated.as_str()),
                ("MOCK_ANNOTATED_OBJECT", TAG_OBJECT),
            ]
            .into_iter()
            .chain(extra)
            .collect::<Vec<_>>(),
        );
        assert_resolver_rejected(&f, &output);
        assert!(!f.calls().contains("git/ref/heads/main"));
    }

    for extra in [
        vec![("MOCK_MAIN", "malformed-main-sha")],
        vec![("MOCK_MAIN_FAIL", "true")],
        vec![("MOCK_COMPARE_FAIL", "true")],
        vec![("GITHUB_REPOSITORY", "fork/repo")],
        vec![("MOCK_COMPARE_SOURCE", MAIN)],
    ] {
        let f = Fixture::new();
        let ref_value = resolver_ref(SHA);
        let output = f.resolve(
            &[("MOCK_REF", ref_value.as_str())]
                .into_iter()
                .chain(extra)
                .collect::<Vec<_>>(),
        );
        assert_resolver_rejected(&f, &output);
        if !f.calls().contains("compare/") {
            assert!(!f.calls().contains("--method POST"));
        }
    }
}

fn publisher_job_scheduled_for_assets_output(
    condition: &str,
    automatic: Option<&str>,
    preflight_result: Option<&str>,
    publish_assets: Option<&str>,
) -> Result<bool, &'static str> {
    let condition = condition
        .trim()
        .strip_prefix("${{")
        .and_then(|condition| condition.strip_suffix("}}"))
        .ok_or("missing GitHub expression delimiters")?;
    let required_clauses = [
        "always()",
        "needs.release-target.result == 'success'",
        "needs.validate-artifacts.result == 'success'",
        "needs.release-target.outputs.automatic == 'true'",
        "needs.crate-preflight.result == 'success'",
        "needs.release-target.outputs.automatic == 'false'",
        "needs.crate-preflight.result == 'skipped'",
        "needs.release-target.outputs.publish_assets == 'true'",
    ];
    if required_clauses
        .iter()
        .any(|clause| condition.matches(*clause).count() != 1)
    {
        return Err("publisher gate is missing or duplicates a required condition");
    }
    let normalized = required_clauses
        .iter()
        .fold(condition.to_owned(), |expression, clause| {
            expression.replacen(*clause, "x", 1)
        });
    if normalized.split_whitespace().collect::<String>() != "x&&x&&x&&((x&&x)||(x&&x))&&x" {
        return Err("unsupported publisher gate expression");
    }

    let preflight_succeeded = match (automatic, preflight_result) {
        (Some("true"), Some("success")) | (Some("false"), Some("skipped")) => true,
        (Some("true"), Some(_)) | (Some("false"), Some(_)) => false,
        _ => return Err("missing or invalid publisher producer state"),
    };
    let publish_assets = match publish_assets {
        Some("true") => true,
        Some("false") => false,
        _ => return Err("missing or invalid publish_assets output"),
    };
    Ok(preflight_succeeded && publish_assets)
}

#[test]
fn legacy_dry_run_resolves_without_scheduling_the_publisher() {
    let f = Fixture::new();
    let ref_value = resolver_ref(SHA);
    let output = f.resolve(&[("MOCK_REF", ref_value.as_str()), ("MANUAL_DRY_RUN", "true")]);
    assert_success(&output);
    let outputs = f.output();
    assert!(outputs.contains("should-publish=true\n"), "{outputs}");
    assert!(outputs.contains("dry-run=true\n"), "{outputs}");
    assert!(outputs.contains("publish_assets=false\n"), "{outputs}");

    let workflow: yaml_serde::Value = yaml_serde::from_str(include_str!(
        "../../../../../../.github/workflows/release.yml"
    ))
    .unwrap();
    let publisher_job = &workflow["jobs"]["publish-release-assets"];
    assert!(publisher_job["needs"]
        .as_sequence()
        .unwrap()
        .iter()
        .any(|job| { job.as_str() == Some("release-target") }));
    let condition = publisher_job["if"].as_str().unwrap();
    let automatic = outputs
        .lines()
        .find_map(|line| line.strip_prefix("automatic="));
    let publish_assets = outputs
        .lines()
        .find_map(|line| line.strip_prefix("publish_assets="));
    assert_eq!(automatic, Some("false"));
    assert_eq!(publish_assets, Some("false"));
    assert_eq!(
        publisher_job_scheduled_for_assets_output(
            condition,
            automatic,
            Some("skipped"),
            publish_assets,
        ),
        Ok(false)
    );
    assert_eq!(
        publisher_job_scheduled_for_assets_output(
            condition,
            Some("false"),
            Some("skipped"),
            Some("true"),
        ),
        Ok(true)
    );
    assert_eq!(
        publisher_job_scheduled_for_assets_output(
            condition,
            Some("true"),
            Some("success"),
            Some("true"),
        ),
        Ok(true)
    );
    for (automatic, preflight_result) in [
        ("true", "failure"),
        ("true", "skipped"),
        ("false", "success"),
    ] {
        assert_eq!(
            publisher_job_scheduled_for_assets_output(
                condition,
                Some(automatic),
                Some(preflight_result),
                Some("true"),
            ),
            Ok(false),
            "scheduled publisher with automatic={automatic}, preflight={preflight_result}",
        );
    }

    let required_clauses = [
        "always()",
        "needs.release-target.result == 'success'",
        "needs.validate-artifacts.result == 'success'",
        "needs.release-target.outputs.automatic == 'true'",
        "needs.crate-preflight.result == 'success'",
        "needs.release-target.outputs.automatic == 'false'",
        "needs.crate-preflight.result == 'skipped'",
        "needs.release-target.outputs.publish_assets == 'true'",
    ];
    for clause in required_clauses {
        let missing = condition.replacen(clause, "", 1);
        assert_ne!(
            missing, condition,
            "missing-condition mutation did not apply"
        );
        assert!(
            publisher_job_scheduled_for_assets_output(
                &missing,
                Some("false"),
                Some("skipped"),
                publish_assets,
            )
            .is_err(),
            "missing required condition was accepted: {clause}"
        );
        let duplicated = condition.replace(clause, &format!("{clause} && {clause}"));
        assert!(
            publisher_job_scheduled_for_assets_output(
                &duplicated,
                Some("false"),
                Some("skipped"),
                publish_assets,
            )
            .is_err(),
            "duplicate required condition was accepted: {clause}"
        );
    }
    let bypassed = condition.replace(
        required_clauses[7],
        "true || needs.release-target.outputs.publish_assets == 'true'",
    );
    assert!(publisher_job_scheduled_for_assets_output(
        &bypassed,
        Some("false"),
        Some("skipped"),
        publish_assets,
    )
    .is_err());
    let unsupported_after_false = condition.replace(
        required_clauses[7],
        "needs.release-target.outputs.publish_assets == 'true' && true",
    );
    assert!(publisher_job_scheduled_for_assets_output(
        &unsupported_after_false,
        Some("false"),
        Some("skipped"),
        Some("false"),
    )
    .is_err());
    assert!(publisher_job_scheduled_for_assets_output(
        condition,
        None,
        Some("skipped"),
        Some("false"),
    )
    .is_err());
    assert!(publisher_job_scheduled_for_assets_output(
        condition,
        Some("false"),
        Some("skipped"),
        None,
    )
    .is_err());
    f.assert_no_writes();
}

#[test]
fn legacy_publisher_rechecks_fresh_tag_and_main_before_upload_and_allows_advancement() {
    let light_ref = resolver_ref(SHA);
    for (draft, complete_assets) in [(true, true), (false, false)] {
        let f = Fixture::new();
        prepare_legacy_draft(&f, &light_ref, complete_assets);
        if !draft {
            let mut release = f.release();
            release["draft"] = json!(false);
            fs::write(f.root.join("release"), release.to_string()).unwrap();
        }
        let release_before = f.release_snapshot();
        let output = f.execute(
            &publisher(),
            &[
                ("AUTOMATIC", "false"),
                ("MOCK_MAIN", NEXT_MAIN),
                ("MOCK_COMPARISON", "ahead"),
            ],
        );
        assert_success(&output);
        assert_fresh_legacy_guard_precedes_upload(&f.calls());
        assert_eq!(f.release_snapshot(), release_before);
        assert_eq!(f.release()["draft"], draft);
        assert!(!f.calls().contains("--method POST"));
        assert!(!f.calls().contains("--method PATCH"));
        assert_eq!(f.calls().matches("release upload v2.0.0 ").count(), 1);
    }

    let annotated_ref = json!({"object":{"type":"tag","sha":TAG_OBJECT}}).to_string();
    let f = Fixture::new();
    prepare_legacy_draft(&f, &annotated_ref, true);
    fs::write(f.root.join("ref"), &annotated_ref).unwrap();
    let output = f.execute(
        &publisher(),
        &[
            ("AUTOMATIC", "false"),
            ("MOCK_FINAL_REF", annotated_ref.as_str()),
            ("MOCK_ANNOTATED_OBJECT", TAG_OBJECT),
            ("MOCK_ANNOTATED_TARGET", SHA),
            ("MOCK_FINAL_ANNOTATED_OBJECT", TAG_OBJECT),
            ("MOCK_FINAL_ANNOTATED_TARGET", SHA),
            ("MOCK_MAIN", NEXT_MAIN),
            ("MOCK_COMPARISON", "ahead"),
        ],
    );
    assert_success(&output);
    assert_fresh_legacy_guard_precedes_upload(&f.calls());
    let calls = f.calls();
    assert_eq!(
        calls
            .matches(&format!("git/tags/{TAG_OBJECT} --jq .object.sha"))
            .count(),
        2,
        "{calls}"
    );
}

#[test]
fn legacy_publisher_rejects_late_history_and_tag_races_without_mutation() {
    let light_ref = resolver_ref(SHA);
    for (draft, complete_assets, extra) in [
        (true, true, vec![("MOCK_COMPARISON", "diverged")]),
        (false, false, vec![("MOCK_COMPARE_FAIL", "true")]),
        (true, true, vec![("MOCK_COMPARISON", "malformed-status")]),
        (true, true, vec![("MOCK_MAIN", "malformed-main-sha")]),
        (true, true, vec![("MOCK_MAIN_FAIL", "true")]),
    ] {
        let f = Fixture::new();
        prepare_legacy_draft(&f, &light_ref, complete_assets);
        if !draft {
            let mut release = f.release();
            release["draft"] = json!(false);
            fs::write(f.root.join("release"), release.to_string()).unwrap();
        }
        let release_before = f.release_snapshot();
        let assets_before = f.assets_snapshot();
        let mut overrides = vec![("AUTOMATIC", "false"), ("MOCK_MAIN", NEXT_MAIN)];
        overrides.extend(extra);
        let output = f.execute(&publisher(), &overrides);
        assert_publisher_rejected_without_mutation(&f, &output, &release_before, &assets_before);
        assert!(!f.calls().contains("release upload"));
        assert!(f.calls().contains("git/ref/heads/main"));
    }

    for (final_ref, tag_fail_after) in [
        (resolver_ref(MAIN), "0"),
        ("null".to_owned(), "0"),
        (light_ref.clone(), "2"),
    ] {
        let f = Fixture::new();
        prepare_legacy_draft(&f, &light_ref, true);
        let release_before = f.release_snapshot();
        let assets_before = f.assets_snapshot();
        let output = f.execute(
            &publisher(),
            &[
                ("AUTOMATIC", "false"),
                ("MOCK_TAG_CHANGE_AFTER", "2"),
                ("MOCK_TAG_FAIL_AFTER", tag_fail_after),
                ("MOCK_FINAL_REF", final_ref.as_str()),
            ],
        );
        assert_publisher_rejected_without_mutation(&f, &output, &release_before, &assets_before);
        assert_eq!(f.calls().matches("git/ref/tags/v2.0.0").count(), 2);
        assert!(!f.calls().contains("git/ref/heads/main"));
    }

    let annotated_ref = json!({"object":{"type":"tag","sha":TAG_OBJECT}}).to_string();
    let changed_annotation = json!({"object":{"type":"tag","sha":NEW_TAG_OBJECT}}).to_string();
    let f = Fixture::new();
    prepare_legacy_draft(&f, &annotated_ref, true);
    fs::write(f.root.join("ref"), &annotated_ref).unwrap();
    let release_before = f.release_snapshot();
    let assets_before = f.assets_snapshot();
    let output = f.execute(
        &publisher(),
        &[
            ("AUTOMATIC", "false"),
            ("MOCK_TAG_CHANGE_AFTER", "2"),
            ("MOCK_FINAL_REF", changed_annotation.as_str()),
            ("MOCK_ANNOTATED_OBJECT", TAG_OBJECT),
            ("MOCK_ANNOTATED_TARGET", SHA),
            ("MOCK_FINAL_ANNOTATED_OBJECT", NEW_TAG_OBJECT),
            ("MOCK_FINAL_ANNOTATED_TARGET", MAIN),
        ],
    );
    assert_publisher_rejected_without_mutation(&f, &output, &release_before, &assets_before);
    let calls = f.calls();
    assert!(calls.contains(&format!("git/tags/{NEW_TAG_OBJECT} --jq .object.sha")));
    assert!(!calls.contains("git/ref/heads/main"));
    assert!(!calls.contains("release upload"));
}
