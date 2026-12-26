use super::*;

#[test]
fn pr165_shaped_complete_metadata_transition_is_lightweight() {
    let base = base_files();
    let head = bumped(&base, "4.0.5", "4.0.6");
    assert_eq!(
        classify_metadata_diff(&base, &head),
        MetadataDecision::Eligible {
            old_version: "4.0.5".into(),
            new_version: "4.0.6".into()
        }
    );
}
#[test]
fn classifier_keeps_raw_crlf_metadata_ineligible() {
    let base = base_files();
    let mut head = bumped(&base, "4.0.5", "4.0.6");
    for path in METADATA_PATHS {
        let text = String::from_utf8(head[path].clone()).unwrap();
        head.insert(path.to_string(), text.replace('\n', "\r\n").into_bytes());
    }
    assert!(matches!(
        classify_metadata_diff(&base, &head),
        MetadataDecision::Full { .. }
    ));
}

#[test]
fn pr167_shaped_complete_metadata_transition_is_lightweight() {
    let base = base_files();
    let head = bumped(&base, "4.0.5", "5.0.0");
    assert_eq!(
        classify_metadata_diff(&base, &head),
        MetadataDecision::Eligible {
            old_version: "4.0.5".into(),
            new_version: "5.0.0".into()
        }
    );
}
#[test]
fn metadata_classifier_rejects_partial_mismatch_external_lock_and_history_edits() {
    let base = base_files();
    let mut head = bumped(&base, "4.0.5", "4.0.6");
    head.remove("crates/xtask/Cargo.toml");
    assert!(matches!(
        classify_metadata_diff(&base, &head),
        MetadataDecision::Full { .. }
    ));
    let mut head = bumped(&base, "4.0.5", "4.0.6");
    head.insert(
        "crates/k-wiki/Cargo.toml".into(),
        String::from_utf8(head["crates/k-wiki/Cargo.toml"].clone())
            .unwrap()
            .replace("version = \"4.0.6\", path", "version = \"4.0.7\", path")
            .into_bytes(),
    );
    assert_eq!(
        classify_metadata_diff(&base, &head),
        MetadataDecision::Full {
            reason_code: "version-mismatch"
        }
    );
    let mut head = bumped(&base, "4.0.5", "4.0.6");
    head.insert(
        "Cargo.lock".into(),
        String::from_utf8(head["Cargo.lock"].clone())
            .unwrap()
            .replace("1.0.0", "1.0.1")
            .into_bytes(),
    );
    assert_eq!(
        classify_metadata_diff(&base, &head),
        MetadataDecision::Full {
            reason_code: "metadata-not-eligible"
        }
    );
    let mut head = bumped(&base, "4.0.5", "4.0.6");
    head.insert(
        "CHANGELOG.md".into(),
        String::from_utf8(head["CHANGELOG.md"].clone())
            .unwrap()
            .replace("old release notes", "edited release notes")
            .into_bytes(),
    );
    assert_eq!(
        classify_metadata_diff(&base, &head),
        MetadataDecision::Full {
            reason_code: "metadata-not-eligible"
        }
    );
}
#[test]
fn metadata_classifier_rejects_duplicate_and_decoy_contexts() {
    let base = base_files();
    let mut head = bumped(&base, "4.0.5", "4.0.6");
    head.insert(
        "Cargo.toml".into(),
        String::from_utf8(head["Cargo.toml"].clone())
            .unwrap()
            .replace(
                "version = \"4.0.6\"",
                "# version = \"4.0.6\"\nversion = \"4.0.6\"",
            )
            .into_bytes(),
    );
    assert_eq!(
        classify_metadata_diff(&base, &head),
        MetadataDecision::Full {
            reason_code: "metadata-not-eligible"
        }
    );
    let mut head = bumped(&base, "4.0.5", "4.0.6");
    head.insert(
        ".release-please-manifest.json".into(),
        b"{\n  \".\": \"4.0.6\",\n  \".\": \"4.0.6\"\n}\n".to_vec(),
    );
    assert_eq!(
        classify_metadata_diff(&base, &head),
        MetadataDecision::Full {
            reason_code: "metadata-not-eligible"
        }
    );
}
#[test]
fn metadata_recognizers_reject_multiline_comment_context_and_duplicate_workspace_records() {
    let base = base_files();
    for replacement in [
        "version = \"4.0.6\" # trailing comment",
        concat!("version = ", "\"\"\"", "\n4.0.6\n", "\"\"\""),
        "version = \"4.0.6\"\n[package]\nversion = \"4.0.6\"",
    ] {
        let mut head = bumped(&base, "4.0.5", "4.0.6");
        head.insert(
            "Cargo.toml".into(),
            String::from_utf8(head["Cargo.toml"].clone())
                .unwrap()
                .replacen("version = \"4.0.6\"", replacement, 1)
                .into_bytes(),
        );
        assert!(matches!(
            classify_metadata_diff(&base, &head),
            MetadataDecision::Full { .. }
        ));
    }

    let mut head = bumped(&base, "4.0.5", "4.0.6");
    let lock = String::from_utf8(head["Cargo.lock"].clone()).unwrap();
    head.insert(
        "Cargo.lock".into(),
        lock.replace(
            "[[package]]\nname = \"xtask\"",
            "[[package]]\nname = \"xtask\"\nversion = \"4.0.6\"\n\n[[package]]\nname = \"xtask\"",
        )
        .into_bytes(),
    );
    assert!(matches!(
        classify_metadata_diff(&base, &head),
        MetadataDecision::Full { .. }
    ));
}

#[test]
fn classifier_requires_strictly_increasing_versions_and_new_changelog_section() {
    let base = base_files();
    let mut equal = bumped(&base, "4.0.5", "4.0.5");
    assert_eq!(
        classify_metadata_diff(&base, &equal),
        MetadataDecision::Full {
            reason_code: "version-transition-invalid"
        }
    );
    equal = bumped(&base, "4.0.5", "4.0.6");
    let changelog = String::from_utf8(equal["CHANGELOG.md"].clone()).unwrap();
    equal.insert(
        "CHANGELOG.md".into(),
        changelog.replace("## [4.0.4]", "## [4.0.6]").into_bytes(),
    );
    assert_eq!(
        classify_metadata_diff(&base, &equal),
        MetadataDecision::Full {
            reason_code: "metadata-not-eligible"
        }
    );
}

#[test]
fn release_dates_apply_gregorian_century_rules_and_fixed_width() {
    use crate::ci::changelog::valid_date;
    assert!(valid_date("2000-02-29"));
    assert!(valid_date("2024-02-29"));
    for invalid in [
        "1900-02-29",
        "2100-02-29",
        "2024-04-31",
        "2024-2-29",
        "2024-01-00",
        "2024-12-٣",
    ] {
        assert!(!valid_date(invalid), "{invalid}");
    }
}

#[test]
fn candidate_input_normalizes_crlf_without_removing_bare_cr() {
    let input = b"a\r\nb\rc\r\r\nd\r";
    assert_eq!(
        crate::ci::candidate::normalize_crlf_pairs(input),
        b"a\nb\rc\r\nd\r"
    );
}

#[test]
fn masking_rejects_overlapping_ranges_even_when_files_match() {
    use crate::ci::{transition::masked_equal, Span};
    let spans = [Span { start: 0, end: 3 }, Span { start: 2, end: 4 }];
    assert!(!masked_equal(b"1234", &spans, b"1234", &spans));
}

#[test]
fn package_version_span_accounts_for_indentation_and_unicode_comments() {
    use crate::ci::toml::{recognize_toml, TomlTarget};
    let bytes = "# naïve\n[package]\n name = \"graph\"\n   version  =   \"2.4.6\"\n".as_bytes();
    let versions = recognize_toml(bytes, TomlTarget::Package, "graph").unwrap();
    let span = versions[0].1;
    assert_eq!(&bytes[span.start..span.end], b"2.4.6");
}

#[test]
fn lock_package_stops_collecting_keys_at_non_package_table() {
    let text =
        b"[[package]]\nname = \"xtask\"\nversion = \"1.2.3\"\n[metadata]\nname = \"other\"\n";
    let packages = crate::ci::lock::parse_lock_packages(text).unwrap();
    assert_eq!(packages.len(), 1);
    assert_eq!(packages[0].name.as_deref(), Some("xtask"));
}
