use super::load_commands::dependencies::parse_dependencies;
use super::{parse_macos_minimum, parse_rpaths};

#[test]
fn source_archive_accepts_comment_metadata_without_extracting_it() {
    let root = super::super::unique_temp_dir("openssl_pax_source").unwrap();
    let archive_path = root.join("source.tar.gz");
    let file = std::fs::File::create(&archive_path).unwrap();
    let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
    let mut archive = tar::Builder::new(encoder);
    let metadata = b"52 comment=fe686e15d84334b284f883118ed92f64b409b3aa\n";
    let mut header = tar::Header::new_gnu();
    header.set_entry_type(tar::EntryType::new(b'g'));
    header.set_size(metadata.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    archive
        .append_data(&mut header, "pax_global_header", &metadata[..])
        .unwrap();
    let mut directory = tar::Header::new_gnu();
    directory.set_entry_type(tar::EntryType::Directory);
    directory.set_size(0);
    directory.set_mode(0o755);
    directory.set_cksum();
    archive
        .append_data(&mut directory, super::SOURCE_TOP, std::io::empty())
        .unwrap();
    let mut license = tar::Header::new_gnu();
    license.set_size(7);
    license.set_mode(0o644);
    license.set_cksum();
    archive
        .append_data(
            &mut license,
            format!("{}/LICENSE.txt", super::SOURCE_TOP),
            &b"license"[..],
        )
        .unwrap();
    archive.into_inner().unwrap().finish().unwrap();
    let destination = root.join("extracted");
    std::fs::create_dir(&destination).unwrap();
    super::extract_verified_source(&archive_path, &destination, &destination.join("source"))
        .unwrap();
    assert_eq!(
        std::fs::read(destination.join("source/LICENSE.txt")).unwrap(),
        b"license"
    );
    assert!(!destination.join("pax_global_header").exists());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn dylib_dependency_parser_filters_only_matching_install_id() {
    let text = "/package/libcodebasegraph-ssl-3.6.2.dylib:\n\t/producer/libssl.3.dylib (compatibility version 3.0.0, current version 3.0.0)\n\t@loader_path/libcodebasegraph-crypto-3.6.2.dylib (compatibility version 3.0.0, current version 3.0.0)\n";
    assert_eq!(
        parse_dependencies(text, Some("/producer/libssl.3.dylib")).unwrap(),
        ["@loader_path/libcodebasegraph-crypto-3.6.2.dylib"]
    );
    assert!(parse_dependencies(text, Some("/wrong/libssl.dylib")).is_err());
    assert_eq!(
        parse_dependencies(text, None).unwrap(),
        [
            "/producer/libssl.3.dylib",
            "@loader_path/libcodebasegraph-crypto-3.6.2.dylib"
        ]
    );
}

#[test]
fn dependency_parser_preserves_paths_with_spaces() {
    let text = "/tmp/package with spaces/lib.dylib:\n\t@loader_path/libcodebasegraph-crypto-3.6.2.dylib (compatibility version 3.0.0, current version 3.0.0)\n\t/usr/lib/libSystem.B.dylib (compatibility version 1.0.0, current version 1356.0.0)\n";
    assert_eq!(
        parse_dependencies(text, None).unwrap(),
        [
            "@loader_path/libcodebasegraph-crypto-3.6.2.dylib",
            "/usr/lib/libSystem.B.dylib"
        ]
    );
}

#[test]
fn minimum_version_parser_reads_macos_build_and_legacy_commands() {
    let build = "Load command 1\n      cmd LC_BUILD_VERSION\n  cmdsize 32\n platform MACOS\n    minos 13.3\n      sdk 26.5\n";
    let legacy = "Load command 1\n      cmd LC_VERSION_MIN_MACOSX\n  cmdsize 16\n  version 10.13\n      sdk 14.0\n";
    assert_eq!(parse_macos_minimum(build).unwrap(), (13, 3, 0));
    assert_eq!(parse_macos_minimum(legacy).unwrap(), (10, 13, 0));
    assert!(parse_macos_minimum("cmd LC_BUILD_VERSION\n platform IOS\n minos 13.0\n").is_err());
    assert!(
        parse_macos_minimum("cmd LC_BUILD_VERSION\n platform MACOS\n minos invalid\n").is_err()
    );
}

#[test]
fn rpath_parser_reads_and_rejects_malformed_entries() {
    let text = "Load command 1\n      cmd LC_RPATH\n  cmdsize 32\n      path @loader_path/../lib (offset 12)\n";
    assert_eq!(parse_rpaths(text).unwrap(), ["@loader_path/../lib"]);
    assert!(parse_rpaths("cmd LC_RPATH\n cmdsize 8\n").is_err());
    assert!(parse_rpaths("cmd LC_LOAD_DYLIB\n").unwrap().is_empty());
}

#[test]
fn version_parser_preserves_short_versions_and_rejects_extra_components() {
    use super::load_commands::parse_version;
    assert_eq!(parse_version("13.2").unwrap(), (13, 2, 0));
    assert!(parse_version("13.2.1.0").is_err());
}

#[test]
fn staging_root_rejects_existing_files_before_downloading() {
    let root = crate::unique_temp_dir("openssl-not-empty").unwrap();
    std::fs::write(root.join("sentinel"), b"existing").unwrap();
    let err = super::source::ensure_fresh_root(&root).unwrap_err();
    assert!(err.contains("not fresh and empty"));
    assert_eq!(std::fs::read(root.join("sentinel")).unwrap(), b"existing");
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn archive_paths_must_be_normal_and_under_the_pinned_directory() {
    use super::archive::validate_path;
    use std::path::Path;
    let top = Path::new(super::SOURCE_TOP);
    assert!(validate_path(&top.join("LICENSE.txt")).is_ok());
    assert!(validate_path(&top.join("../other")).is_err());
    assert!(validate_path(Path::new("other/LICENSE.txt")).is_err());
}

#[test]
fn executable_dependency_policy_requires_both_openssl_libraries() {
    use super::{dependencies::validate, CRYPTO_SOURCE_NAME, SSL_SOURCE_NAME};
    let path = std::path::Path::new("graph");
    let mut libs = std::collections::BTreeMap::new();
    libs.insert(SSL_SOURCE_NAME, SSL_SOURCE_NAME.into());
    assert!(validate(path, true, &libs).is_err());
    libs.insert(CRYPTO_SOURCE_NAME, CRYPTO_SOURCE_NAME.into());
    assert!(validate(path, true, &libs).is_ok());
}
