use crate::macos;
use crate::native_package::set_executable;
use crate::native_package::write_internal_checksums;
use crate::native_target::NativeTarget;
use crate::support::copy_file;
use std::fs;
use std::path::Path;

pub(super) fn stage(
    target: NativeTarget,
    package: &Path,
    runtime: Option<&Path>,
) -> Result<(), String> {
    fs::create_dir_all(package).map_err(|error| error.to_string())?;

    let (graph_name, wiki_name) = target.binary_names();
    for name in [graph_name, wiki_name] {
        copy_file(Path::new("target/release").join(name), package.join(name))?;
    }
    for name in ["install.sh", "install.ps1"] {
        copy_file(Path::new("release/install").join(name), package.join(name))?;
    }
    for name in [graph_name, wiki_name, "install.sh"] {
        set_executable(&package.join(name))?;
    }
    if let Some(library_dir) = runtime {
        macos::stage_runtime(library_dir, package)?;
    }
    write_internal_checksums(package, target)
}
