use super::*;

#[test]
fn immutable_git_diff_requires_ancestor_and_exact_metadata_paths() {
    let fixture = Fixture::new();
    let base = base_files();
    let base_sha = fixture.commit(&base, "base");
    let head = bumped(&base, "4.0.5", "4.0.6");
    let head_sha = fixture.commit(&head, "metadata release");
    assert_eq!(
        acquire_and_classify(&fixture.root, &base_sha, &head_sha),
        MetadataDecision::Eligible {
            old_version: "4.0.5".into(),
            new_version: "4.0.6".into()
        }
    );
    assert_eq!(
        acquire_and_classify(&fixture.root, &head_sha, &base_sha),
        MetadataDecision::Full {
            reason_code: "base-not-ancestor"
        }
    );
    let mut unrelated = head.clone();
    unrelated.insert("src/lib.rs".into(), b"code change\n".to_vec());
    let unrelated_sha = fixture.commit(&unrelated, "unrelated code");
    assert_eq!(
        acquire_and_classify(&fixture.root, &head_sha, &unrelated_sha),
        MetadataDecision::Full {
            reason_code: "changed-path-set"
        }
    );
}
#[test]
fn git_path_names_are_nul_delimited_and_extra_paths_force_full() {
    let fixture = Fixture::new();
    let base = base_files();
    let base_sha = fixture.commit(&base, "base");
    let head = bumped(&base, "4.0.5", "4.0.6");
    let head_sha = fixture.commit(&head, "release");
    let extra = fixture.root.join("unrelated-extra.txt");
    fs::write(&extra, "not metadata\n").unwrap();
    git(&fixture.root, ["add", "--all"]);
    git(
        &fixture.root,
        [
            "-c",
            "user.name=COD-108 tests",
            "-c",
            "user.email=cod108@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "extra portable path",
        ],
    );
    let with_extra = String::from_utf8(git_output(&fixture.root, ["rev-parse", "HEAD"]).stdout)
        .unwrap()
        .trim()
        .to_string();
    assert_eq!(
        acquire_and_classify(&fixture.root, &head_sha, &with_extra),
        MetadataDecision::Full {
            reason_code: "changed-path-set"
        }
    );
    assert_ne!(base_sha, head_sha);
}

#[cfg(unix)]
#[test]
fn git_newline_path_names_remain_nul_delimited() {
    let fixture = Fixture::new();
    let base = base_files();
    fixture.commit(&base, "base");
    let head = bumped(&base, "4.0.5", "4.0.6");
    let head_sha = fixture.commit(&head, "release");
    let newline_path = fixture.root.join("unrelated name\nwith newline.txt");
    fs::write(&newline_path, "not metadata\n").unwrap();
    git(&fixture.root, ["add", "--all"]);
    git(
        &fixture.root,
        [
            "-c",
            "user.name=COD-108 tests",
            "-c",
            "user.email=cod108@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "newline path",
        ],
    );
    let with_newline = String::from_utf8(git_output(&fixture.root, ["rev-parse", "HEAD"]).stdout)
        .unwrap()
        .trim()
        .to_string();
    assert_eq!(
        acquire_and_classify(&fixture.root, &head_sha, &with_newline),
        MetadataDecision::Full {
            reason_code: "changed-path-set"
        }
    );
}

#[test]
fn git_acquisition_failures_select_full_and_same_sha_is_full() {
    let fixture = Fixture::new();
    let files = base_files();
    let sha = fixture.commit(&files, "base");
    assert_eq!(
        acquire_and_classify(&fixture.root, &sha, &sha),
        MetadataDecision::Full {
            reason_code: "changed-path-set"
        }
    );
    assert_eq!(
        acquire_and_classify(&fixture.root, &"0".repeat(40), &sha),
        MetadataDecision::Full {
            reason_code: "git-acquisition-failed"
        }
    );
    assert_eq!(
        acquire_and_classify(&fixture.root.join("missing"), &sha, &sha),
        MetadataDecision::Full {
            reason_code: "git-acquisition-failed"
        }
    );
}

#[test]
fn raw_diff_parser_accepts_newline_names_and_rejects_unknown_or_truncated_records() {
    use crate::ci::diff::parse_raw_diff;

    let valid = b":100644 100644 1111111111111111111111111111111111111111 2222222222222222222222222222222222222222 M\0a\nfile.txt\0";
    let parsed = parse_raw_diff(valid).unwrap();
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].path, "a\nfile.txt");
    assert!(matches!(parse_raw_diff(b":100644 100644 1111111111111111111111111111111111111111 2222222222222222222222222222222222222222 Q\0name\0"), Err("git-acquisition-failed")));
    assert!(matches!(parse_raw_diff(b":100644 100644 1111111111111111111111111111111111111111 2222222222222222222222222222222222222222 M\0"), Err("git-acquisition-failed")));
    assert!(matches!(parse_raw_diff(b":100644 100644 1111111111111111111111111111111111111111 2222222222222222222222222222222222222222 M\0path\0trailing"), Err("git-acquisition-failed")));
}

#[cfg(unix)]
#[test]
fn immutable_git_diff_rejects_executable_metadata_modes() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = Fixture::new();
    let base = base_files();
    let base_sha = fixture.commit(&base, "base");
    let head = bumped(&base, "4.0.5", "4.0.6");
    let _head_sha = fixture.commit(&head, "metadata version update");
    let changelog = fixture.root.join("CHANGELOG.md");
    let mut permissions = fs::metadata(&changelog).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&changelog, permissions).unwrap();
    git(&fixture.root, ["add", "CHANGELOG.md"]);
    git(
        &fixture.root,
        ["update-index", "--chmod=+x", "CHANGELOG.md"],
    );
    git(
        &fixture.root,
        [
            "-c",
            "user.name=COD-108 tests",
            "-c",
            "user.email=cod108@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "executable metadata",
        ],
    );
    let executable_sha = String::from_utf8(git_output(&fixture.root, ["rev-parse", "HEAD"]).stdout)
        .unwrap()
        .trim()
        .to_string();
    assert_eq!(
        acquire_and_classify(&fixture.root, &base_sha, &executable_sha),
        MetadataDecision::Full {
            reason_code: "unsafe-file-mode"
        }
    );
    assert_ne!(base_sha, _head_sha);
}

#[test]
fn immutable_git_diff_rejects_submodule_mode() {
    let fixture = Fixture::new();
    let base = base_files();
    let base_sha = fixture.commit(&base, "base");
    let head = bumped(&base, "4.0.5", "4.0.6");
    let _head_sha = fixture.commit(&head, "metadata version update");
    git(
        &fixture.root,
        [
            "update-index",
            "--add",
            "--cacheinfo",
            "160000",
            &base_sha,
            "CHANGELOG.md",
        ],
    );
    git(
        &fixture.root,
        [
            "-c",
            "user.name=COD-108 tests",
            "-c",
            "user.email=cod108@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "submodule metadata",
        ],
    );
    let submodule_sha = String::from_utf8(git_output(&fixture.root, ["rev-parse", "HEAD"]).stdout)
        .unwrap()
        .trim()
        .to_string();
    assert!(matches!(
        acquire_and_classify(&fixture.root, &base_sha, &submodule_sha),
        MetadataDecision::Full { .. }
    ));
}

#[test]
fn immutable_git_diff_rejects_added_deleted_and_symlink_paths() {
    let fixture = Fixture::new();
    let base = base_files();
    let base_sha = fixture.commit(&base, "base");
    let mut head = bumped(&base, "4.0.5", "4.0.6");
    head.remove("crates/xtask/Cargo.toml");
    let head_sha = fixture.commit(&head, "delete metadata file");
    assert_eq!(
        acquire_and_classify(&fixture.root, &base_sha, &head_sha),
        MetadataDecision::Full {
            reason_code: "changed-path-set"
        }
    );
    #[cfg(unix)]
    {
        let mut symlinked = bumped(&base, "4.0.5", "4.0.6");
        symlinked.remove("CHANGELOG.md");
        let path = fixture.root.join("CHANGELOG.md");
        let _ = fs::remove_file(&path);
        std::os::unix::fs::symlink("Cargo.toml", &path).unwrap();
        git(&fixture.root, ["add", "--all"]);
        git(
            &fixture.root,
            [
                "-c",
                "user.name=COD-108 tests",
                "-c",
                "user.email=cod108@example.invalid",
                "commit",
                "--quiet",
                "-m",
                "symlink changelog",
            ],
        );
        let sha = String::from_utf8(git_output(&fixture.root, ["rev-parse", "HEAD"]).stdout)
            .unwrap()
            .trim()
            .to_string();
        assert_eq!(
            acquire_and_classify(&fixture.root, &base_sha, &sha),
            MetadataDecision::Full {
                reason_code: "changed-path-set"
            }
        );
        let _ = symlinked;
    }
}

#[test]
fn mode_rejects_duplicate_flags_before_querying_git() {
    let args = ["--repo", "one", "--repo", "two"]
        .map(String::from)
        .to_vec();
    assert_eq!(
        crate::ci::mode::run_ci_mode(args).unwrap_err(),
        "ci-mode option repeated: --repo"
    );
}

#[test]
fn raw_diff_preserves_distinct_failures_for_added_and_unrecognized_status() {
    use crate::ci::diff::parse_raw_diff;
    for (status, reason) in [("A", "changed-path-set"), ("?", "git-acquisition-failed")] {
        let record = format!(
            ":100644 100644 {} {} {status}\0file\0",
            "a".repeat(40),
            "b".repeat(40)
        );
        assert_eq!(parse_raw_diff(record.as_bytes()).err(), Some(reason));
    }
}
