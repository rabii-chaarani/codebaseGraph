use crate::macos::{run, DEPLOYMENT_TARGET};
use crate::macos::{CRYPTO_SOURCE_NAME, SSL_SOURCE_NAME};
use std::fs;
use std::{path::Path, process::Command};

pub(super) fn configure(
    source: &Path,
    library_dir: &Path,
    openssl_dir: &Path,
) -> Result<(), String> {
    let mut configure = Command::new("perl");
    configure.current_dir(source).arg("Configure").args([
        "darwin64-arm64-cc",
        "shared",
        "no-tests",
        "no-apps",
        "no-module",
    ]);
    configure
        .arg(format!("--prefix={}", library_dir.display()))
        .arg(format!("--libdir={}", library_dir.display()))
        .arg(format!("--openssldir={}", openssl_dir.display()));
    clean_openssl_build_environment(&mut configure);
    configure
        .env("CC", "clang")
        .env("MACOSX_DEPLOYMENT_TARGET", DEPLOYMENT_TARGET);
    run(&mut configure, "OpenSSL arm64 configuration")
}

pub(super) fn install(source: &Path) -> Result<(), String> {
    let jobs = std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1);
    let mut build = Command::new("make");
    build
        .current_dir(source)
        .arg(format!("-j{jobs}"))
        .arg("install_sw");
    clean_openssl_build_environment(&mut build);
    build.env("MACOSX_DEPLOYMENT_TARGET", DEPLOYMENT_TARGET);
    run(&mut build, "OpenSSL shared-library build and install")
}

fn clean_openssl_build_environment(command: &mut Command) {
    for key in [
        "OPENSSL_CONF",
        "OPENSSL_CONF_INCLUDE",
        "OPENSSL_MODULES",
        "OPENSSL_ENGINES",
        "OPENSSL_INIT_SETTINGS",
        "CFLAGS",
        "CPPFLAGS",
        "LDFLAGS",
        "CC",
        "CXX",
        "AR",
        "RANLIB",
        "CROSS_COMPILE",
        "MAKEFLAGS",
        "MFLAGS",
    ] {
        command.env_remove(key);
    }
}

pub(super) fn links(library_dir: &Path) -> Result<(), String> {
    for (link, target) in [
        ("libssl.dylib", SSL_SOURCE_NAME),
        ("libcrypto.dylib", CRYPTO_SOURCE_NAME),
    ] {
        let path = library_dir.join(link);
        let metadata = fs::symlink_metadata(&path).map_err(|error| {
            format!(
                "OpenSSL build did not produce linker symlink {}: {error}",
                path.display()
            )
        })?;
        if !metadata.file_type().is_symlink()
            || fs::read_link(&path).map_err(|error| error.to_string())? != Path::new(target)
        {
            return Err(format!(
                "OpenSSL linker symlink is invalid: {}",
                path.display()
            ));
        }
    }
    Ok(())
}
