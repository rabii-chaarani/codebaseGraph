use crate::native_target::NativeTarget;
use flate2::Compression;
use flate2::GzBuilder;
use std::fs::File;
use std::io::Write;
use std::path::Path;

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
