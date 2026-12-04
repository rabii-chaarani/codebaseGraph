use crate::macos;
use crate::native_target::NativeTarget;
use crate::support::copy_file;
use crate::support::run_command;
use crate::support::sha256_file;
use flate2::read::GzDecoder;
use flate2::Compression;
use flate2::GzBuilder;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::Path;
use std::process::Command;

#[cfg(unix)]
pub(crate) fn set_executable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = fs::metadata(path)
        .map_err(|error| error.to_string())?
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).map_err(|error| error.to_string())
}

#[cfg(not(unix))]
pub(crate) fn set_executable(_path: &Path) -> Result<(), String> {
    Ok(())
}

pub(crate) fn create_native_archive(
    package: &Path,
    archive_path: &Path,
    target: NativeTarget,
) -> Result<(), String> {
    let file = File::create(archive_path)
        .map_err(|error| format!("failed to create {}: {error}", archive_path.display()))?;
    let encoder = GzBuilder::new()
        .mtime(0)
        .write(file, Compression::default());
    let mut archive = tar::Builder::new(encoder);
    for (name, mode) in target.package_files() {
        append_deterministic_file(&mut archive, &package.join(name), name, mode)?;
    }
    let encoder = archive
        .into_inner()
        .map_err(|error| format!("failed to finish tar archive: {error}"))?;
    encoder
        .finish()
        .map_err(|error| format!("failed to finish gzip archive: {error}"))?;
    Ok(())
}

fn append_deterministic_file<W: Write>(
    archive: &mut tar::Builder<W>,
    source: &Path,
    name: &str,
    mode: u32,
) -> Result<(), String> {
    let mut file = File::open(source)
        .map_err(|error| format!("failed to open {}: {error}", source.display()))?;
    let size = file.metadata().map_err(|error| error.to_string())?.len();
    let mut header = tar::Header::new_gnu();
    header.set_size(size);
    header.set_mode(mode);
    header.set_uid(0);
    header.set_gid(0);
    header.set_mtime(0);
    header.set_cksum();
    archive
        .append_data(&mut header, name, &mut file)
        .map_err(|error| format!("failed to append {name}: {error}"))
}

pub(crate) fn extract_and_validate_native_archive(
    archive_path: &Path,
    target: NativeTarget,
    destination: &Path,
) -> Result<(), String> {
    fs::create_dir_all(destination).map_err(|error| error.to_string())?;
    let file = File::open(archive_path)
        .map_err(|error| format!("failed to open {}: {error}", archive_path.display()))?;
    let mut archive = tar::Archive::new(GzDecoder::new(file));
    let expected = expected_package_files(target);
    let mut actual = BTreeSet::new();
    for entry in archive.entries().map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        if !entry.header().entry_type().is_file() {
            return Err("native archive contains a non-file entry".to_string());
        }
        let path = entry.path().map_err(|error| error.to_string())?;
        let text = path
            .to_str()
            .ok_or_else(|| "native archive contains a non-UTF-8 path".to_string())?;
        if !expected.contains(text) || !actual.insert(text.to_string()) {
            return Err(format!(
                "unexpected or duplicate native archive entry: {text}"
            ));
        }
    }
    if actual != expected {
        return Err(format!(
            "native archive entries do not match contract: expected {expected:?}, got {actual:?}"
        ));
    }

    let file = File::open(archive_path).map_err(|error| error.to_string())?;
    tar::Archive::new(GzDecoder::new(file))
        .unpack(destination)
        .map_err(|error| format!("failed to extract {}: {error}", archive_path.display()))?;
    for executable in [target.binary_names().0, target.binary_names().1] {
        set_executable(&destination.join(executable))?;
    }
    set_executable(&destination.join("install.sh"))?;
    validate_internal_checksums(destination, target)
}

pub(crate) fn expected_package_files(target: NativeTarget) -> BTreeSet<String> {
    target
        .package_files()
        .into_iter()
        .map(|(name, _)| name.to_string())
        .collect()
}

pub(crate) fn write_internal_checksums(
    directory: &Path,
    target: NativeTarget,
) -> Result<(), String> {
    let mut text = String::new();
    for name in target.payload_files() {
        text.push_str(&format!(
            "{}  {name}\n",
            sha256_file(&directory.join(name))?
        ));
    }
    fs::write(directory.join("checksums.txt"), text).map_err(|error| error.to_string())
}

pub(crate) fn validate_internal_checksums(
    directory: &Path,
    target: NativeTarget,
) -> Result<(), String> {
    let text = fs::read_to_string(directory.join("checksums.txt"))
        .map_err(|error| format!("failed to read checksums.txt: {error}"))?;
    let mut checksums = BTreeMap::new();
    for line in text.lines() {
        let Some((digest, name)) = line.split_once("  ") else {
            return Err(format!("invalid checksums.txt line: {line:?}"));
        };
        if digest.len() != 64
            || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
            || name.bytes().any(|byte| byte.is_ascii_whitespace())
            || checksums
                .insert(name.to_string(), digest.to_ascii_lowercase())
                .is_some()
        {
            return Err(format!("invalid checksums.txt line: {line:?}"));
        }
    }
    let expected_names: BTreeSet<String> = target
        .payload_files()
        .into_iter()
        .map(str::to_string)
        .collect();
    if checksums.keys().cloned().collect::<BTreeSet<_>>() != expected_names {
        return Err("checksums.txt does not contain the exact packaged payload".to_string());
    }
    for (name, expected) in checksums {
        let actual = sha256_file(&directory.join(&name))?;
        if actual != expected {
            return Err(format!("SHA256 mismatch for {name}"));
        }
    }
    Ok(())
}

pub(crate) fn dry_run_installer(
    target: NativeTarget,
    extracted: &Path,
    install_bin: &Path,
) -> Result<(), String> {
    let mut command = if target == NativeTarget::WindowsX86_64 {
        let mut command = Command::new("pwsh");
        command
            .arg("-File")
            .arg(extracted.join("install.ps1"))
            .arg("-SourceDir")
            .arg(extracted)
            .arg("-BinDir")
            .arg(install_bin)
            .arg("-DryRun");
        command
    } else {
        let mut command = Command::new("bash");
        command
            .arg(extracted.join("install.sh"))
            .arg("--source-dir")
            .arg(extracted)
            .arg("--bin-dir")
            .arg(install_bin)
            .arg("--dry-run");
        command
    };
    run_command(&mut command, "packaged installer dry-run")
}

pub(crate) fn install_macos_package(
    source: &Path,
    destination: &Path,
    dry_run: bool,
) -> Result<(), String> {
    let mut command = Command::new("/bin/bash");
    command
        .arg(source.join("install.sh"))
        .arg("--source-dir")
        .arg(source)
        .arg("--bin-dir")
        .arg(destination);
    if dry_run {
        command.arg("--dry-run");
    }
    run_command(&mut command, "packaged macOS installer")
}

pub(crate) fn verify_macos_install_rejects_bad_runtime(
    source: &Path,
    destination: &Path,
    staging: &Path,
) -> Result<(), String> {
    let target = NativeTarget::MacosArm64;
    let before = target
        .payload_files()
        .into_iter()
        .map(|name| sha256_file(&destination.join(name)).map(|digest| (name, digest)))
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    for failure in ["missing", "corrupt", "incompatible"] {
        let broken = staging.join(format!("{failure} runtime"));
        fs::create_dir(&broken).map_err(|error| error.to_string())?;
        for (name, _) in target.package_files() {
            copy_file(source.join(name), broken.join(name))?;
        }
        let library = broken.join(macos::PAYLOAD_FILES[0]);
        if failure == "missing" {
            fs::remove_file(&library).map_err(|error| error.to_string())?;
        } else {
            fs::write(&library, b"not a compatible Mach-O library\n")
                .map_err(|error| error.to_string())?;
            if failure == "incompatible" {
                write_internal_checksums(&broken, target)?;
            }
        }
        for dry_run in [true, false] {
            if install_macos_package(&broken, destination, dry_run).is_ok() {
                return Err(format!("installer accepted {failure} bundled runtime"));
            }
            for (name, digest) in &before {
                if sha256_file(&destination.join(name))? != *digest {
                    return Err(format!("{failure} runtime changed installed {name}"));
                }
            }
        }
    }
    Ok(())
}
