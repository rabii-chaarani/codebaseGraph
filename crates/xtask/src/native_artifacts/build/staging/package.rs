use crate::macos;
use crate::native_package::set_executable;
use crate::native_package::write_internal_checksums;
use crate::native_target::NativeTarget;
use crate::support::copy_file;
use std::fs;
use std::path::Path;

pub(super) fn stage(target: NativeTarget, package: &Path) -> Result<(), String> {
    fs::create_dir(package).map_err(|error| {
        format!(
            "failed to create fresh package {}: {error}",
            package.display()
        )
    })?;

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
    if target == NativeTarget::MacosArm64 {
        macos::sign_package(package)?;
    }
    write_internal_checksums(package, target)
}

#[test]
fn staging_root_rejects_existing_files_before_copying() {
    let root = crate::unique_temp_dir("occupied-package").unwrap();
    fs::write(root.join("sentinel"), b"existing").unwrap();
    let err = stage(NativeTarget::MacosArm64, &root).unwrap_err();
    assert!(err.contains("create fresh package"));
    assert_eq!(fs::read(root.join("sentinel")).unwrap(), b"existing");
    assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
    fs::remove_dir_all(root).unwrap();
}
