mod cargo;
mod package;
mod provenance;
mod smoke;
use crate::macos;
use crate::native_package::create_native_archive;
use crate::native_target::NativeTarget;
use std::path::Path;

use cargo::build_native_binaries;
use provenance::write_provenance;
pub(super) fn assemble(
    target: NativeTarget,
    version: &str,
    commit_sha: &str,
    output: &Path,
    staging: &Path,
) -> Result<(), String> {
    let runtime = if target == NativeTarget::MacosArm64 {
        Some(macos::prepare_openssl(&staging.join("openssl"))?)
    } else {
        None
    };
    build_native_binaries(target, runtime.as_deref())?;
    let package = staging.join("package");
    package::stage(target, &package, runtime.as_deref())?;
    let archive_name = target.archive_name(version);
    let archive_path = output.join(&archive_name);
    create_native_archive(&package, &archive_path, target)?;
    write_provenance(
        &archive_path,
        archive_name,
        output,
        version,
        commit_sha,
        target,
    )?;
    smoke::verify(target, staging, &archive_path)?;
    println!("{}", archive_path.display());
    Ok(())
}
