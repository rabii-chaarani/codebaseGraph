use crate::args::parse_options;
use crate::args::required_option;
use crate::args::validate_commit_sha;
use crate::graph_smoke::smoke_artifact;
use crate::macos;
use crate::native_package::create_native_archive;
use crate::native_package::dry_run_installer;
use crate::native_package::extract_and_validate_native_archive;
use crate::native_package::install_macos_package;
use crate::native_package::set_executable;
use crate::native_package::verify_macos_install_rejects_bad_runtime;
use crate::native_package::write_internal_checksums;
use crate::native_target::ensure_native_host;
use crate::native_target::NativeTarget;
use crate::native_target::NATIVE_TARGETS;
use crate::release_metadata::release_version;
use crate::release_metadata::release_version_from_tag;
use crate::support::all_files_under;
use crate::support::copy_file;
use crate::support::run_command;
use crate::support::sha256_file;
use crate::support::unique_temp_dir;
use crate::wiki_smoke::smoke_wiki_artifact;
use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct NativeProvenance {
    pub(crate) schema_version: u32,
    pub(crate) commit_sha: String,
    pub(crate) version: String,
    pub(crate) target: String,
    pub(crate) archive: String,
    pub(crate) archive_sha256: String,
}

pub(crate) fn native_artifact(args: Vec<String>) -> Result<(), String> {
    let options = parse_options(&args, &["--target", "--commit-sha", "--output"])?;
    let target = NativeTarget::parse(required_option(&options, "--target")?)?;
    let commit_sha = required_option(&options, "--commit-sha")?;
    validate_commit_sha(commit_sha)?;
    let output = Path::new(required_option(&options, "--output")?);
    ensure_native_host(target)?;

    let version = release_version()?;
    fs::create_dir_all(output).map_err(|error| {
        format!(
            "failed to create artifact output {}: {error}",
            output.display()
        )
    })?;

    let staging = unique_temp_dir(&format!("native_artifact_{}", target.as_str()))?;
    let result = (|| {
        let runtime = if target == NativeTarget::MacosArm64 {
            Some(macos::prepare_openssl(&staging.join("openssl"))?)
        } else {
            None
        };
        build_native_binaries(target, runtime.as_deref())?;
        build_and_smoke_native_archive(
            target,
            &version,
            commit_sha,
            output,
            &staging,
            runtime.as_deref(),
        )
    })();
    let _ = fs::remove_dir_all(&staging);
    result
}

pub(crate) fn validate_native_artifacts(args: Vec<String>) -> Result<(), String> {
    let options = parse_options(&args, &["--input", "--tag", "--commit-sha"])?;
    let input = Path::new(required_option(&options, "--input")?);
    let tag = required_option(&options, "--tag")?;
    let commit_sha = required_option(&options, "--commit-sha")?;
    validate_commit_sha(commit_sha)?;
    let version = release_version_from_tag(tag)?;
    validate_native_artifact_set(input, &version, commit_sha)
}

fn configure_native_build(command: &mut Command, runtime: Option<&Path>) {
    if let Some(library_dir) = runtime {
        command
            .env("OPENSSL_LIB_DIR", library_dir)
            .env("MACOSX_DEPLOYMENT_TARGET", "13.3");
        let flags = env::var("RUSTFLAGS").unwrap_or_default();
        command.env_remove("CARGO_ENCODED_RUSTFLAGS").env(
            "RUSTFLAGS",
            format!("{flags} -C link-arg=-Wl,-headerpad_max_install_names"),
        );
    }
}

fn build_native_binaries(target: NativeTarget, runtime: Option<&Path>) -> Result<(), String> {
    let mut graph = Command::new("cargo");
    configure_native_build(&mut graph, runtime);
    graph.args(["build", "--locked", "--release", "--bin", "codebase-graph"]);
    if target.uses_windows_extensions() {
        graph.args(["--features", "bundled-windows-extensions"]);
    }
    run_command(&mut graph, "codebase-graph release build")?;

    let mut wiki = Command::new("cargo");
    configure_native_build(&mut wiki, runtime);
    wiki.args([
        "build",
        "--locked",
        "--release",
        "-p",
        "k-wiki",
        "--bin",
        "k-wiki",
    ]);
    if target.uses_windows_extensions() {
        wiki.args(["--features", "bundled-windows-extensions"]);
    }
    run_command(&mut wiki, "k-wiki release build")
}

fn build_and_smoke_native_archive(
    target: NativeTarget,
    version: &str,
    commit_sha: &str,
    output: &Path,
    staging: &Path,
    runtime: Option<&Path>,
) -> Result<(), String> {
    let package = staging.join("package");
    let extracted = staging.join("extracted");
    let install_bin = staging.join("install-bin");
    fs::create_dir_all(&package).map_err(|error| error.to_string())?;

    let (graph_name, wiki_name) = target.binary_names();
    copy_file(
        Path::new("target/release").join(graph_name),
        package.join(graph_name),
    )?;
    copy_file(
        Path::new("target/release").join(wiki_name),
        package.join(wiki_name),
    )?;
    copy_file("release/install/install.sh", package.join("install.sh"))?;
    copy_file("release/install/install.ps1", package.join("install.ps1"))?;
    set_executable(&package.join(graph_name))?;
    set_executable(&package.join(wiki_name))?;
    set_executable(&package.join("install.sh"))?;

    if let Some(library_dir) = runtime {
        macos::stage_runtime(library_dir, &package)?;
    }
    write_internal_checksums(&package, target)?;

    let archive_name = target.archive_name(version);
    let archive_path = output.join(&archive_name);
    create_native_archive(&package, &archive_path, target)?;
    let archive_sha256 = sha256_file(&archive_path)?;
    fs::write(
        output.join(format!("{archive_name}.sha256")),
        format!("{archive_sha256}  {archive_name}\n"),
    )
    .map_err(|error| error.to_string())?;
    let provenance = NativeProvenance {
        schema_version: 1,
        commit_sha: commit_sha.to_string(),
        version: version.to_string(),
        target: target.as_str().to_string(),
        archive: archive_name.clone(),
        archive_sha256,
    };
    fs::write(
        output.join("provenance.json"),
        serde_json::to_vec_pretty(&provenance).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;

    extract_and_validate_native_archive(&archive_path, target, &extracted)?;
    dry_run_installer(target, &extracted, &install_bin)?;
    if target == NativeTarget::MacosArm64 {
        macos::validate_package(&extracted)?;
        let installed = staging.join("installed bin with spaces");
        install_macos_package(&extracted, &installed, false)?;
        macos::validate_package(&installed)?;
        smoke_artifact(&installed.join(graph_name))?;
        smoke_wiki_artifact(&installed.join(wiki_name))?;
        verify_macos_install_rejects_bad_runtime(&extracted, &installed, staging)?;
    } else {
        smoke_artifact(&extracted.join(graph_name))?;
        smoke_wiki_artifact(&extracted.join(wiki_name))?;
    }
    println!("{}", archive_path.display());
    Ok(())
}

pub(crate) fn validate_native_artifact_set(
    input: &Path,
    version: &str,
    commit_sha: &str,
) -> Result<(), String> {
    if !input.is_dir() {
        return Err(format!(
            "artifact input is not a directory: {}",
            input.display()
        ));
    }
    let files = all_files_under(input);
    let provenance_files: Vec<PathBuf> = files
        .iter()
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| name == "provenance.json")
        })
        .cloned()
        .collect();
    if provenance_files.len() != NATIVE_TARGETS.len() {
        return Err(format!(
            "expected {} provenance files, found {}",
            NATIVE_TARGETS.len(),
            provenance_files.len()
        ));
    }

    let mut validated_targets = BTreeSet::new();
    let mut expected_files = BTreeSet::new();
    for provenance_path in provenance_files {
        let provenance: NativeProvenance =
            serde_json::from_slice(&fs::read(&provenance_path).map_err(|error| error.to_string())?)
                .map_err(|error| format!("invalid {}: {error}", provenance_path.display()))?;
        if provenance.schema_version != 1 {
            return Err(format!(
                "unsupported provenance schema: {}",
                provenance.schema_version
            ));
        }
        if provenance.commit_sha != commit_sha || provenance.version != version {
            return Err(format!(
                "mixed release provenance in {}: expected {commit_sha}/{version}, got {}/{}",
                provenance_path.display(),
                provenance.commit_sha,
                provenance.version
            ));
        }
        let target = NativeTarget::parse(&provenance.target)?;
        if !validated_targets.insert(target) {
            return Err(format!("duplicate provenance target: {}", target.as_str()));
        }
        let expected_archive = target.archive_name(version);
        if provenance.archive != expected_archive {
            return Err(format!(
                "provenance archive mismatch for {}: expected {expected_archive}, got {}",
                target.as_str(),
                provenance.archive
            ));
        }
        let parent = provenance_path
            .parent()
            .ok_or_else(|| "provenance file has no parent directory".to_string())?;
        let archive_path = parent.join(&expected_archive);
        let sidecar_path = parent.join(format!("{expected_archive}.sha256"));
        let actual_sha = sha256_file(&archive_path)?;
        if provenance.archive_sha256 != actual_sha {
            return Err(format!(
                "archive SHA256 does not match provenance for {expected_archive}"
            ));
        }
        let expected_sidecar = format!("{actual_sha}  {expected_archive}");
        let sidecar = fs::read_to_string(&sidecar_path)
            .map_err(|error| format!("failed to read {}: {error}", sidecar_path.display()))?;
        if sidecar.trim_end() != expected_sidecar {
            return Err(format!("invalid SHA256 sidecar for {expected_archive}"));
        }
        let extracted = unique_temp_dir(&format!("validate_{}", target.as_str()))?;
        let validation = extract_and_validate_native_archive(&archive_path, target, &extracted);
        let _ = fs::remove_dir_all(&extracted);
        validation?;
        expected_files.extend([provenance_path, archive_path, sidecar_path]);
    }

    let all_targets: BTreeSet<NativeTarget> = NATIVE_TARGETS.into_iter().collect();
    if validated_targets != all_targets {
        return Err(format!(
            "native artifact targets are incomplete: expected {all_targets:?}, got {validated_targets:?}"
        ));
    }
    let actual_files: BTreeSet<PathBuf> = files.into_iter().collect();
    if actual_files != expected_files {
        return Err("artifact input contains unexpected or missing files".to_string());
    }
    println!("validated {} native artifact targets", NATIVE_TARGETS.len());
    Ok(())
}
