#![cfg(unix)]

use crate::native_package::{expected_package_files, set_executable, write_internal_checksums};
use crate::native_target::NativeTarget;
use crate::support::{sha256_file, unique_temp_dir};
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn installer_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../release/install/install.sh")
}

fn fixture() -> (PathBuf, PathBuf, PathBuf) {
    let root = unique_temp_dir("macos_installer")
        .unwrap()
        .join("fixture with spaces");
    let source = root.join("release payload");
    let destination = root.join("installed files");
    fs::create_dir_all(&source).unwrap();

    let (graph, wiki) = NativeTarget::MacosArm64.binary_names();
    for name in [graph, wiki] {
        let binary = source.join(name);
        fs::write(&binary, b"#!/bin/sh\nexit 0\n").unwrap();
        set_executable(&binary).unwrap();
    }
    write_internal_checksums(&source, NativeTarget::MacosArm64).unwrap();
    (root, source, destination)
}

fn test_path(root: &Path) -> std::ffi::OsString {
    let bin = root.join("fake host tools");
    fs::create_dir_all(&bin).unwrap();
    let uname = bin.join("uname");
    fs::write(
        &uname,
        "#!/bin/sh\ncase \"$1\" in -s) echo Darwin ;; -m) echo arm64 ;; esac\n",
    )
    .unwrap();
    set_executable(&uname).unwrap();
    env::join_paths(std::iter::once(bin).chain(env::split_paths(&env::var_os("PATH").unwrap())))
        .unwrap()
}

fn invoke(root: &Path, source: &Path, destination: &Path, dry_run: bool) -> Output {
    let mut command = Command::new("bash");
    command
        .arg(installer_path())
        .arg("--source-dir")
        .arg(source)
        .arg("--bin-dir")
        .arg(destination)
        .env("PATH", test_path(root));
    if dry_run {
        command.arg("--dry-run");
    }
    command.output().unwrap()
}

fn installed_snapshot(destination: &Path) -> BTreeSet<(String, String)> {
    fs::read_dir(destination)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            (
                path.file_name().unwrap().to_string_lossy().into_owned(),
                sha256_file(&path).unwrap(),
            )
        })
        .collect()
}

fn preserve_existing_files(destination: &Path) -> BTreeSet<(String, String)> {
    fs::create_dir_all(destination).unwrap();
    let (graph, wiki) = NativeTarget::MacosArm64.binary_names();
    fs::write(destination.join(graph), b"previous graph binary").unwrap();
    fs::write(destination.join(wiki), b"previous wiki binary").unwrap();
    fs::write(
        destination.join("libcodebasegraph-ssl-3.6.2.dylib"),
        b"existing runtime",
    )
    .unwrap();
    fs::write(
        destination.join("existing sidecar"),
        b"previous unrelated sidecar",
    )
    .unwrap();
    installed_snapshot(destination)
}

fn run_fails_before_destination_changes(root: &Path, source: &Path, destination: &Path) {
    let before = preserve_existing_files(destination);
    let output = invoke(root, source, destination, false);
    assert!(
        !output.status.success(),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(installed_snapshot(destination), before);
}

#[test]
fn dry_run_validates_all_payloads_without_creating_destination() {
    let (root, source, destination) = fixture();
    let output = invoke(&root, &source, &destination, true);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!destination.exists());
    fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

#[cfg(unix)]
#[test]
fn real_install_places_only_verified_binaries_in_spaced_directory() {
    use std::os::unix::fs::PermissionsExt;

    let (root, source, destination) = fixture();
    let output = invoke(&root, &source, &destination, false);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let expected: BTreeSet<String> = NativeTarget::MacosArm64
        .payload_files()
        .into_iter()
        .map(str::to_string)
        .collect();
    let actual: BTreeSet<String> = fs::read_dir(&destination)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(actual, expected);
    for name in NativeTarget::MacosArm64.payload_files() {
        assert_eq!(
            sha256_file(&source.join(name)).unwrap(),
            sha256_file(&destination.join(name)).unwrap()
        );
        let mode = fs::metadata(destination.join(name))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o755, "mode for {name}");
    }
    assert_eq!(expected_package_files(NativeTarget::MacosArm64).len(), 5);
    fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

#[cfg(unix)]
#[test]
fn missing_corrupt_and_symlink_payloads_preserve_existing_destination_files() {
    use std::os::unix::fs::symlink;

    let (root, source, destination) = fixture();
    for name in NativeTarget::MacosArm64.payload_files() {
        let selected_path = source.join(name);
        let saved = fs::read(&selected_path).unwrap();

        fs::remove_file(&selected_path).unwrap();
        run_fails_before_destination_changes(&root, &source, &destination);
        fs::write(&selected_path, &saved).unwrap();

        fs::write(&selected_path, b"corrupted payload bytes").unwrap();
        run_fails_before_destination_changes(&root, &source, &destination);
        fs::write(&selected_path, &saved).unwrap();
    }

    let selected_path = source.join(NativeTarget::MacosArm64.binary_names().0);
    let saved = fs::read(&selected_path).unwrap();
    fs::remove_file(&selected_path).unwrap();
    let external = root.join("outside runtime");
    fs::write(&external, &saved).unwrap();
    symlink(&external, &selected_path).unwrap();
    assert!(selected_path.is_symlink());
    run_fails_before_destination_changes(&root, &source, &destination);

    fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

#[cfg(unix)]
#[test]
fn invalid_inventory_rows_and_obsolete_runtime_preserve_destination() {
    let (root, source, destination) = fixture();
    let checksum_path = source.join("checksums.txt");
    let valid = fs::read_to_string(&checksum_path).unwrap();
    let rows: Vec<&str> = valid.lines().collect();
    let duplicate = format!("{}\n{}\n", rows[0], rows[0]);
    let malformed = format!(
        "not-a-digest  {}\n",
        NativeTarget::MacosArm64.binary_names().0
    );
    let traversal = format!("{}  ../payload\n", "0".repeat(64));
    let unknown = format!("{}\n{}", valid.trim_end(), traversal);
    let missing = rows[1..].join("\n");

    for manifest in [duplicate, malformed, unknown, missing] {
        fs::write(&checksum_path, manifest).unwrap();
        run_fails_before_destination_changes(&root, &source, &destination);
    }

    let mut mixed_rows = valid;
    for name in [
        "libcodebasegraph-ssl-9.8.7.dylib",
        "libcodebasegraph-crypto-3.6.2.dylib",
        "openssl-3.6.2-LICENSE.txt",
    ] {
        fs::write(source.join(name), b"retired payload").unwrap();
        mixed_rows.push_str(&format!(
            "{}  {name}\n",
            sha256_file(&source.join(name)).unwrap()
        ));
        fs::write(&checksum_path, &mixed_rows).unwrap();
        run_fails_before_destination_changes(&root, &source, &destination);
    }
    fs::remove_dir_all(root.parent().unwrap()).unwrap();
}

#[cfg(unix)]
#[test]
fn nonzero_binary_probe_preserves_existing_destination_files() {
    let (root, source, destination) = fixture();
    let graph = source.join(NativeTarget::MacosArm64.binary_names().0);
    fs::write(&graph, b"#!/bin/sh\nexit 17\n").unwrap();
    set_executable(&graph).unwrap();
    write_internal_checksums(&source, NativeTarget::MacosArm64).unwrap();
    run_fails_before_destination_changes(&root, &source, &destination);
    fs::remove_dir_all(root.parent().unwrap()).unwrap();
}
