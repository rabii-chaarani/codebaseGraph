use super::load_commands::dependencies::parse_dependencies;
use super::{parse_macos_minimum, parse_rpaths};

#[test]
fn package_rejects_source_metadata_and_unexpected_paths_before_unpacking() {
    use crate::{native_package::extract_and_validate_native_archive, native_target::NativeTarget};
    let root = crate::unique_temp_dir("package-inventory").unwrap();
    for (name, kind) in [
        ("pax_global_header", tar::EntryType::new(b'g')),
        ("openssl-3.6.2", tar::EntryType::Directory),
        ("libcodebasegraph-ssl-3.6.2.dylib", tar::EntryType::Regular),
        ("../outside", tar::EntryType::Regular),
    ] {
        let archive_path = root.join("payload.tar.gz");
        let file = std::fs::File::create(&archive_path).unwrap();
        let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
        let mut archive = tar::Builder::new(encoder);
        let mut header = tar::Header::new_gnu();
        header.as_mut_bytes()[..name.len()].copy_from_slice(name.as_bytes());
        header.set_entry_type(kind);
        header.set_size(0);
        header.set_mode(0o644);
        header.set_cksum();
        archive.append(&header, std::io::empty()).unwrap();
        archive.into_inner().unwrap().finish().unwrap();
        let destination = root.join("extracted");
        let err = extract_and_validate_native_archive(
            &archive_path,
            NativeTarget::MacosArm64,
            &destination,
        )
        .unwrap_err();
        assert!(
            err.contains("non-file") || err.contains("unexpected or duplicate"),
            "{err}"
        );
        assert!(std::fs::read_dir(&destination).unwrap().next().is_none());
        assert!(!root.join("outside").exists());
    }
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
fn executable_dependency_policy_requires_only_system_libraries() {
    use super::audit::validate_dependencies;
    let path = std::path::Path::new("graph");
    let mut libs = vec![
        "/usr/lib/libSystem.B.dylib".to_string(),
        "/System/Library/Frameworks/Foundation.framework/Foundation".into(),
    ];
    assert!(validate_dependencies(path, &libs).is_ok());
    for name in [
        "@executable_path/libssl.3.dylib",
        "@loader_path/libcrypto.3.dylib",
        "/usr/lib/../../tmp/unsafe.dylib",
    ] {
        libs.push(name.to_owned());
        assert!(validate_dependencies(path, &libs).is_err());
        libs.pop();
    }
    libs.extend(["libssl.3.dylib".into(), "libcrypto.3.dylib".into()]);
    assert!(validate_dependencies(path, &libs).is_err());
}
