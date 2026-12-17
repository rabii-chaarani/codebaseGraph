use super::{acquire_and_classify, classify_metadata_diff, MetadataDecision, METADATA_PATHS};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Fixture {
    root: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "cod108-ci-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        git(&root, ["init", "--quiet", "-b", "main"]);
        Self { root }
    }
    fn commit(&self, files: &BTreeMap<String, Vec<u8>>, message: &str) -> String {
        for (path, contents) in files {
            let path = self.root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
        git(&self.root, ["add", "--all"]);
        git(
            &self.root,
            [
                "-c",
                "user.name=COD-108 tests",
                "-c",
                "user.email=cod108@example.invalid",
                "commit",
                "--quiet",
                "-m",
                message,
            ],
        );
        String::from_utf8(git_output(&self.root, ["rev-parse", "HEAD"]).stdout)
            .unwrap()
            .trim()
            .to_string()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
fn git<const N: usize>(root: &Path, args: [&str; N]) {
    let output = git_output(root, args);
    assert!(
        output.status.success(),
        "git command {:?} failed ({}): stdout={}, stderr={}",
        args,
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
fn git_output<const N: usize>(root: &Path, args: [&str; N]) -> Output {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .output()
        .unwrap()
}

fn release_log(version: &str, previous: &str, suffix: &str) -> String {
    format!("# Changelog\n\n## [{version}](https://github.com/rabii-chaarani/codebaseGraph/compare/v{previous}...v{version}) (2026-11-01)\n\n### Bug Fixes\n\n* generated release metadata\n\n{suffix}")
}
fn files(version: &str, changelog: String) -> BTreeMap<String, Vec<u8>> {
    let root = format!("{{\n  \".\": \"{version}\"\n}}\n");
    let cargo = format!("[package]\nname = \"codebase-graph\"\nversion = \"{version}\"\nedition = \"2021\"\n\n[workspace]\nmembers = [\".\", \"crates/k-wiki\", \"crates/xtask\"]\n");
    let wiki = format!("[package]\nname = \"k-wiki\"\nversion = \"{version}\"\nedition = \"2021\"\n\n[dependencies]\ncodebase-graph = {{ version = \"{version}\", path = \"../..\" }}\nserde = \"1\"\n");
    let xtask = format!("[package]\nname = \"xtask\"\nversion = \"{version}\"\npublish = false\n");
    let lock = format!("# lock fixture\nversion = 4\n\n[[package]]\nname = \"codebase-graph\"\nversion = \"{version}\"\ndependencies = [\"k-wiki\", \"serde\"]\n\n[[package]]\nname = \"k-wiki\"\nversion = \"{version}\"\ndependencies = [\"codebase-graph\"]\n\n[[package]]\nname = \"xtask\"\nversion = \"{version}\"\ndependencies = [\"serde\"]\n\n[[package]]\nname = \"serde\"\nversion = \"1.0.0\"\nsource = \"registry+https://example.invalid\"\n");
    [
        (".release-please-manifest.json", root.into_bytes()),
        ("Cargo.toml", cargo.into_bytes()),
        ("Cargo.lock", lock.into_bytes()),
        ("CHANGELOG.md", changelog.into_bytes()),
        ("crates/k-wiki/Cargo.toml", wiki.into_bytes()),
        ("crates/xtask/Cargo.toml", xtask.into_bytes()),
    ]
    .into_iter()
    .map(|(path, bytes)| (path.to_string(), bytes))
    .collect()
}
fn base_files() -> BTreeMap<String, Vec<u8>> {
    files(
        "4.0.5",
        release_log(
            "4.0.5",
            "4.0.4",
            "## [4.0.4](https://github.com/rabii-chaarani/codebaseGraph/compare/v4.0.3...v4.0.4) (2026-10-30)\n\nold release notes\n",
        ),
    )
}
fn bumped(base: &BTreeMap<String, Vec<u8>>, old: &str, new: &str) -> BTreeMap<String, Vec<u8>> {
    let mut head = base.clone();
    for path in [
        ".release-please-manifest.json",
        "Cargo.toml",
        "Cargo.lock",
        "crates/k-wiki/Cargo.toml",
        "crates/xtask/Cargo.toml",
    ] {
        head.insert(
            path.to_string(),
            String::from_utf8(base[path].clone())
                .unwrap()
                .replace(old, new)
                .into_bytes(),
        );
    }
    let suffix = String::from_utf8(base["CHANGELOG.md"].clone())
        .unwrap()
        .strip_prefix("# Changelog\n\n")
        .unwrap()
        .to_string();
    head.insert(
        "CHANGELOG.md".into(),
        release_log(new, old, &suffix).into_bytes(),
    );
    head
}

mod checkout;
mod classifier;
mod diff;
