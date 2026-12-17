use super::*;

fn checkout_files() -> BTreeMap<String, Vec<u8>> {
    METADATA_PATHS
        .into_iter()
        .map(|path| (path.to_string(), b"tracked release metadata\n".to_vec()))
        .collect()
}

fn checkout_fixture() -> (Fixture, String) {
    let fixture = Fixture::new();
    let sha = fixture.commit(&checkout_files(), "verified release metadata");
    (fixture, sha)
}

#[test]
fn verify_checkout_accepts_exact_clean_tracked_metadata_and_untracked_build_output() {
    let (fixture, sha) = checkout_fixture();
    fs::write(fixture.root.join("build-output.tmp"), "cargo output").unwrap();
    assert_eq!(crate::ci::verify_checkout(&fixture.root, &sha), Ok(()));
}

#[test]
fn verify_checkout_accepts_stale_stat_without_mutating_index() {
    let (fixture, sha) = checkout_fixture();
    let cargo = fixture.root.join("Cargo.toml");
    let contents = fs::read(&cargo).unwrap();
    let modified = fs::metadata(&cargo).unwrap().modified().unwrap();
    let stale_modified = modified - std::time::Duration::from_secs(10);
    fs::OpenOptions::new()
        .write(true)
        .open(&cargo)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(stale_modified))
        .unwrap();
    assert!(fs::metadata(&cargo).unwrap().modified().unwrap() < modified);
    assert_eq!(fs::read(&cargo).unwrap(), contents);

    let index_path = fixture.root.join(".git/index");
    let index_before = fs::read(&index_path).unwrap();
    assert_eq!(crate::ci::verify_checkout(&fixture.root, &sha), Ok(()));
    assert_eq!(fs::read(&cargo).unwrap(), contents);
    assert_eq!(fs::read(&index_path).unwrap(), index_before);
}

#[test]
fn verify_checkout_rejects_invalid_or_mismatched_sha_and_changed_head() {
    let (fixture, sha) = checkout_fixture();
    assert!(crate::ci::verify_checkout(&fixture.root, "abc")
        .unwrap_err()
        .contains("full 40-character"));
    assert!(crate::ci::verify_checkout(&fixture.root, &"0".repeat(40))
        .unwrap_err()
        .contains("HEAD does not match"));

    let new_sha = fixture.commit(
        &BTreeMap::from([("Cargo.toml".to_string(), b"changed\n".to_vec())]),
        "changed release metadata",
    );
    assert_ne!(sha, new_sha);
    assert!(crate::ci::verify_checkout(&fixture.root, &sha)
        .unwrap_err()
        .contains("HEAD does not match"));
}

#[test]
fn verify_checkout_rejects_staged_unstaged_and_deleted_tracked_files() {
    for staged in [false, true] {
        let (fixture, sha) = checkout_fixture();
        fs::write(fixture.root.join("Cargo.toml"), "modified\n").unwrap();
        if staged {
            git(&fixture.root, ["add", "Cargo.toml"]);
        }
        assert!(
            crate::ci::verify_checkout(&fixture.root, &sha)
                .unwrap_err()
                .contains("tracked changes"),
            "staged={staged}"
        );
    }

    let (fixture, sha) = checkout_fixture();
    fs::remove_file(fixture.root.join("Cargo.lock")).unwrap();
    assert!(crate::ci::verify_checkout(&fixture.root, &sha).is_err());
}

#[test]
fn verify_checkout_rejects_staged_metadata_change_when_worktree_matches_head() {
    let (fixture, sha) = checkout_fixture();
    let metadata = fixture.root.join("Cargo.toml");
    let head_contents = fs::read(&metadata).unwrap();
    fs::write(&metadata, b"staged Cargo metadata change\n").unwrap();
    git(&fixture.root, ["add", "Cargo.toml"]);
    fs::write(&metadata, &head_contents).unwrap();

    let head = git_output(&fixture.root, ["rev-parse", "HEAD"]);
    assert_eq!(String::from_utf8(head.stdout).unwrap().trim(), sha);
    assert_eq!(
        git_output(&fixture.root, ["diff", "--quiet", "--cached", &sha, "--"])
            .status
            .code(),
        Some(1)
    );
    let head_blob = git_output(&fixture.root, ["show", &format!("{sha}:Cargo.toml")]);
    assert!(head_blob.status.success());
    assert_eq!(fs::read(&metadata).unwrap(), head_blob.stdout);
    assert!(crate::ci::verify_checkout(&fixture.root, &sha)
        .unwrap_err()
        .contains("staged tracked changes"));
}

#[test]
fn verify_checkout_allows_clean_assume_unchanged_and_skip_worktree_metadata() {
    for flag in ["--assume-unchanged", "--skip-worktree"] {
        let (fixture, sha) = checkout_fixture();
        git(&fixture.root, ["update-index", flag, "Cargo.toml"]);
        let flags_before = git_output(&fixture.root, ["ls-files", "-v", "-z"]);
        assert!(flags_before.status.success());
        let record = flags_before
            .stdout
            .split(|byte| *byte == 0)
            .find(|record| record.ends_with(b" Cargo.toml"))
            .expect("Cargo.toml is still in the index");
        if flag == "--assume-unchanged" {
            assert!(record.starts_with(b"h "), "{record:?}");
        } else {
            assert!(record.starts_with(b"S "), "{record:?}");
        }
        assert!(
            crate::ci::verify_checkout(&fixture.root, &sha).is_ok(),
            "flag={flag}"
        );
        let flags_after = git_output(&fixture.root, ["ls-files", "-v", "-z"]);
        assert_eq!(flags_after.stdout, flags_before.stdout, "flag={flag}");
    }
}

#[test]
fn verify_checkout_accepts_clean_flagged_metadata_without_mutating_index() {
    for flag in ["--assume-unchanged", "--skip-worktree"] {
        let (fixture, sha) = checkout_fixture();
        git(&fixture.root, ["update-index", flag, "Cargo.toml"]);
        let before = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
        assert!(before.status.success());
        assert!(
            crate::ci::verify_checkout(&fixture.root, &sha).is_ok(),
            "flag={flag}"
        );
        let after = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
        assert_eq!(after.stdout, before.stdout, "flag={flag}");
    }
}

#[test]
fn verify_checkout_rejects_flagged_dirty_metadata_without_mutating_index() {
    for flag in ["--assume-unchanged", "--skip-worktree"] {
        let (fixture, sha) = checkout_fixture();
        git(&fixture.root, ["update-index", flag, "Cargo.toml"]);
        let before = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
        fs::write(fixture.root.join("Cargo.toml"), b"hidden dirty metadata\n").unwrap();
        let error = crate::ci::verify_checkout(&fixture.root, &sha).unwrap_err();
        assert!(error.contains("tracked changes"), "flag={flag}: {error}");
        let after = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
        assert_eq!(after.stdout, before.stdout, "flag={flag}");
    }
}

#[test]
fn verify_checkout_rejects_tracked_changes_hidden_by_assume_unchanged_or_skip_worktree() {
    for flag in ["--assume-unchanged", "--skip-worktree"] {
        let fixture = Fixture::new();
        let mut files = checkout_files();
        files.insert("src/lib.rs".to_string(), b"tracked source\n".to_vec());
        let sha = fixture.commit(&files, "flagged product source");
        git(&fixture.root, ["update-index", flag, "src/lib.rs"]);
        let before = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
        fs::write(
            fixture.root.join("src/lib.rs"),
            b"hidden tracked source change\n",
        )
        .unwrap();

        let flags = git_output(&fixture.root, ["ls-files", "-v", "-z"]);
        assert!(flags.status.success());
        let record = flags
            .stdout
            .split(|byte| *byte == 0)
            .find(|record| record.ends_with(b" src/lib.rs"))
            .expect("src/lib.rs is still in the index");
        assert!(
            record.starts_with(if flag == "--assume-unchanged" {
                b"h "
            } else {
                b"S "
            }),
            "{record:?}"
        );
        assert!(git_output(&fixture.root, ["diff", "--quiet", "--"])
            .status
            .success());
        let error = crate::ci::verify_checkout(&fixture.root, &sha).unwrap_err();
        assert!(error.contains("tracked changes"), "flag={flag}: {error}");
        let after = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
        assert_eq!(after.stdout, before.stdout, "flag={flag}");
    }
}

#[test]
fn verify_checkout_uses_git_normalized_bytes_for_tracked_text() {
    let fixture = Fixture::new();
    let mut files = checkout_files();
    files.insert(
        ".gitattributes".to_string(),
        b"src/*.txt text eol=crlf\n".to_vec(),
    );
    files.insert("src/readme.txt".to_string(), b"normalized line\n".to_vec());
    let sha = fixture.commit(&files, "checkout with normalized text attributes");
    fs::write(fixture.root.join("src/readme.txt"), b"normalized line\r\n").unwrap();
    assert!(git_output(&fixture.root, ["diff", "--quiet", &sha, "--"])
        .status
        .success());
    assert!(crate::ci::verify_checkout(&fixture.root, &sha).is_ok());
}

#[cfg(unix)]
#[test]
fn verify_checkout_accepts_clean_flagged_executable_and_nonexecutable_modes() {
    use std::os::unix::fs::PermissionsExt;

    for (committed_mode, executable, flag) in [
        (0o755, true, "--assume-unchanged"),
        (0o644, false, "--skip-worktree"),
    ] {
        let fixture = Fixture::new();
        git(&fixture.root, ["config", "core.filemode", "true"]);
        let mut files = checkout_files();
        files.insert("src/tool.sh".to_string(), b"#!/bin/sh\nexit 0\n".to_vec());
        fixture.commit(&files, "clean mode flagged source");
        let path = fixture.root.join("src/tool.sh");
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_mode(committed_mode);
        fs::set_permissions(&path, permissions).unwrap();
        let chmod = if executable {
            "--chmod=+x"
        } else {
            "--chmod=-x"
        };
        git(&fixture.root, ["update-index", chmod, "src/tool.sh"]);
        if executable {
            git(
                &fixture.root,
                [
                    "-c",
                    "user.name=COD-110 tests",
                    "-c",
                    "user.email=cod110@example.invalid",
                    "commit",
                    "--quiet",
                    "-m",
                    "commit file mode",
                ],
            );
        }
        let sha = String::from_utf8(git_output(&fixture.root, ["rev-parse", "HEAD"]).stdout)
            .unwrap()
            .trim()
            .to_string();
        git(&fixture.root, ["update-index", flag, "src/tool.sh"]);
        let before = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
        assert!(
            crate::ci::verify_checkout(&fixture.root, &sha).is_ok(),
            "mode={committed_mode:o}"
        );
        let after = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
        assert_eq!(after.stdout, before.stdout);
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o111 != 0,
            executable
        );
    }
}

#[cfg(unix)]
#[test]
fn verify_checkout_rejects_flagged_mode_only_change_without_mutating_index() {
    use std::os::unix::fs::PermissionsExt;

    for (flag, committed_mode, changed_mode) in [
        ("--assume-unchanged", 0o644, 0o755),
        ("--skip-worktree", 0o755, 0o644),
    ] {
        let fixture = Fixture::new();
        git(&fixture.root, ["config", "core.filemode", "true"]);
        let mut files = checkout_files();
        files.insert("src/tool.sh".to_string(), b"#!/bin/sh\nexit 0\n".to_vec());
        fixture.commit(&files, "mode-only flag fixture");
        let path = fixture.root.join("src/tool.sh");
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_mode(committed_mode);
        fs::set_permissions(&path, permissions).unwrap();
        let chmod = if committed_mode == 0o755 {
            "--chmod=+x"
        } else {
            "--chmod=-x"
        };
        git(&fixture.root, ["update-index", chmod, "src/tool.sh"]);
        if committed_mode == 0o755 {
            git(
                &fixture.root,
                [
                    "-c",
                    "user.name=COD-110 tests",
                    "-c",
                    "user.email=cod110@example.invalid",
                    "commit",
                    "--quiet",
                    "-m",
                    "set source mode",
                ],
            );
        }
        let sha = String::from_utf8(git_output(&fixture.root, ["rev-parse", "HEAD"]).stdout)
            .unwrap()
            .trim()
            .to_string();
        git(&fixture.root, ["update-index", flag, "src/tool.sh"]);
        let index_before = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_mode(changed_mode);
        fs::set_permissions(&path, permissions).unwrap();
        let err = crate::ci::verify_checkout(&fixture.root, &sha).unwrap_err();
        assert!(err.contains("mode changes"), "{flag}: {err}");
        let index_after = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
        assert_eq!(index_after.stdout, index_before.stdout, "{flag}");
    }
}

#[cfg(unix)]
#[test]
fn verify_checkout_rejects_unflagged_mode_only_change() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = Fixture::new();
    git(&fixture.root, ["config", "core.filemode", "true"]);
    let mut files = checkout_files();
    files.insert("src/tool.sh".to_string(), b"#!/bin/sh\nexit 0\n".to_vec());
    fixture.commit(&files, "unflagged mode fixture");
    let path = fixture.root.join("src/tool.sh");
    git(&fixture.root, ["update-index", "--chmod=+x", "src/tool.sh"]);
    git(
        &fixture.root,
        [
            "-c",
            "user.name=COD-110 tests",
            "-c",
            "user.email=cod110@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "commit executable source",
        ],
    );
    let sha = String::from_utf8(git_output(&fixture.root, ["rev-parse", "HEAD"]).stdout)
        .unwrap()
        .trim()
        .to_string();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&path, permissions).unwrap();
    let index_before = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o644);
    fs::set_permissions(&path, permissions).unwrap();

    assert!(crate::ci::verify_checkout(&fixture.root, &sha)
        .unwrap_err()
        .contains("tracked changes"));
    let index_after = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
    assert_eq!(index_after.stdout, index_before.stdout);
}

#[cfg(unix)]
#[test]
fn verify_checkout_respects_configured_core_filemode_false_for_flagged_files() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = Fixture::new();
    let mut files = checkout_files();
    files.insert("src/tool.sh".to_string(), b"#!/bin/sh\nexit 0\n".to_vec());
    fixture.commit(&files, "filemode false fixture");
    let path = fixture.root.join("src/tool.sh");
    git(
        &fixture.root,
        [
            "-c",
            "user.name=COD-110 tests",
            "-c",
            "user.email=cod110@example.invalid",
            "update-index",
            "--chmod=+x",
            "src/tool.sh",
        ],
    );
    git(
        &fixture.root,
        [
            "-c",
            "user.name=COD-110 tests",
            "-c",
            "user.email=cod110@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "tracked executable",
        ],
    );
    let sha = String::from_utf8(git_output(&fixture.root, ["rev-parse", "HEAD"]).stdout)
        .unwrap()
        .trim()
        .to_string();
    git(&fixture.root, ["config", "core.filemode", "false"]);
    git(
        &fixture.root,
        ["update-index", "--assume-unchanged", "src/tool.sh"],
    );
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_mode(0o644);
    fs::set_permissions(&path, permissions).unwrap();
    let result = crate::ci::verify_checkout(&fixture.root, &sha);
    assert!(result.is_ok(), "{result:?}");
}

#[test]
fn verify_checkout_rejects_dirty_tracked_source_outside_metadata_set() {
    let fixture = Fixture::new();
    let mut files = checkout_files();
    files.insert("src/lib.rs".to_string(), b"tracked source\n".to_vec());
    let sha = fixture.commit(&files, "source checkout with product file");
    fs::write(
        fixture.root.join("src/lib.rs"),
        b"modified tracked source\n",
    )
    .unwrap();
    assert!(crate::ci::verify_checkout(&fixture.root, &sha)
        .unwrap_err()
        .contains("tracked changes"));
}

#[test]
fn verify_checkout_accepts_clean_flagged_tracked_source_outside_metadata() {
    let fixture = Fixture::new();
    let mut files = checkout_files();
    files.insert("src/lib.rs".to_string(), b"tracked source\n".to_vec());
    let sha = fixture.commit(&files, "source checkout with product file");
    for flag in ["--assume-unchanged", "--skip-worktree"] {
        git(&fixture.root, ["update-index", flag, "src/lib.rs"]);
        let before = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
        assert!(before.status.success());
        let before_bytes = fs::read(fixture.root.join("src/lib.rs")).unwrap();
        let error = crate::ci::verify_checkout(&fixture.root, &sha);
        assert!(error.is_ok(), "flag={flag}: {error:?}");
        let after = git_output(&fixture.root, ["ls-files", "--stage", "-v", "-z"]);
        assert_eq!(after.stdout, before.stdout, "flag={flag}");
        assert_eq!(
            fs::read(fixture.root.join("src/lib.rs")).unwrap(),
            before_bytes
        );
        git(
            &fixture.root,
            ["update-index", "--no-assume-unchanged", "src/lib.rs"],
        );
        git(
            &fixture.root,
            ["update-index", "--no-skip-worktree", "src/lib.rs"],
        );
    }
}

#[test]
fn verify_checkout_rejects_dirty_tracked_source_hidden_by_index_flags_outside_metadata() {
    for flag in ["--assume-unchanged", "--skip-worktree"] {
        let fixture = Fixture::new();
        let mut files = checkout_files();
        files.insert("src/lib.rs".to_string(), b"tracked source\n".to_vec());
        let sha = fixture.commit(&files, "source checkout with product file");
        git(&fixture.root, ["update-index", flag, "src/lib.rs"]);
        fs::write(fixture.root.join("src/lib.rs"), b"changed tracked source\n").unwrap();
        assert!(
            crate::ci::verify_checkout(&fixture.root, &sha).is_err(),
            "flag={flag}"
        );
    }
}

#[test]
fn verify_checkout_rejects_missing_or_untracked_required_metadata() {
    let fixture = Fixture::new();
    let mut files = checkout_files();
    files.remove("crates/xtask/Cargo.toml");
    let sha = fixture.commit(&files, "incomplete release metadata");
    fs::create_dir_all(fixture.root.join("crates/xtask")).unwrap();
    fs::write(
        fixture.root.join("crates/xtask/Cargo.toml"),
        "untracked release metadata\n",
    )
    .unwrap();
    assert!(crate::ci::verify_checkout(&fixture.root, &sha)
        .unwrap_err()
        .contains("not tracked: crates/xtask/Cargo.toml"));
}

#[cfg(unix)]
#[test]
fn verify_checkout_rejects_symlinked_required_metadata() {
    use std::os::unix::fs::symlink;

    let (fixture, sha) = checkout_fixture();
    fs::remove_file(fixture.root.join("Cargo.lock")).unwrap();
    symlink(
        fixture.root.join("Cargo.toml"),
        fixture.root.join("Cargo.lock"),
    )
    .unwrap();
    assert!(crate::ci::verify_checkout(&fixture.root, &sha)
        .unwrap_err()
        .contains("Cargo.lock"));
}

#[test]
fn verify_checkout_rejects_submodule_metadata_mode() {
    let (fixture, _) = checkout_fixture();
    let child = fixture.root.join("submodule-source");
    fs::create_dir_all(&child).unwrap();
    assert!(Command::new("git")
        .args([
            "-C",
            child.to_str().unwrap(),
            "init",
            "--quiet",
            "-b",
            "main"
        ])
        .status()
        .unwrap()
        .success());
    fs::write(child.join("file"), "submodule\n").unwrap();
    assert!(Command::new("git")
        .args(["-C", child.to_str().unwrap(), "add", "file"])
        .status()
        .unwrap()
        .success());
    assert!(Command::new("git")
        .args([
            "-C",
            child.to_str().unwrap(),
            "-c",
            "user.name=COD-110 tests",
            "-c",
            "user.email=cod110@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "submodule source",
        ])
        .status()
        .unwrap()
        .success());
    let submodule_sha = String::from_utf8(git_output(&child, ["rev-parse", "HEAD"]).stdout)
        .unwrap()
        .trim()
        .to_string();
    let cacheinfo = format!("160000,{submodule_sha},crates/xtask/Cargo.toml");
    assert!(Command::new("git")
        .arg("-C")
        .arg(&fixture.root)
        .args(["update-index", "--cacheinfo", cacheinfo.as_str()])
        .status()
        .unwrap()
        .success());
    git(
        &fixture.root,
        [
            "-c",
            "user.name=COD-110 tests",
            "-c",
            "user.email=cod110@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "record submodule mode",
        ],
    );
    let sha = String::from_utf8(git_output(&fixture.root, ["rev-parse", "HEAD"]).stdout)
        .unwrap()
        .trim()
        .to_string();
    assert!(crate::ci::verify_checkout(&fixture.root, &sha)
        .unwrap_err()
        .contains("not a regular tracked file: crates/xtask/Cargo.toml"));
}

#[test]
fn index_records_require_one_unambiguous_path_even_for_embedded_tabs() {
    use crate::ci::index::single_record;
    let fields = single_record(b"100644 abc 0\tfile\tname\0", "index", "file\tname").unwrap();
    assert_eq!(fields.1, "file\tname");
    assert!(single_record(b"a\tb\0c\td\0", "index", "b").is_err());
}

#[test]
fn duplicate_tree_paths_are_never_accepted() {
    let entry = format!("100644 blob {}\tCargo.toml\0", "a".repeat(40));
    let duplicate = entry.repeat(2);
    let error = crate::ci::checkout::parse_tree(duplicate.as_bytes()).unwrap_err();
    assert_eq!(error, "tracked source tree entry is malformed: Cargo.toml");
}
