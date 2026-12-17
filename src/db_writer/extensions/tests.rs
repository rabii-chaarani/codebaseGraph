use super::{bundled_extension_bytes, extension_dir, selected};
use std::path::{Path, PathBuf};

#[test]
fn supports_prebuilt_and_source_built_ladybug_extension_cache_versions() {
    assert_eq!(super::LADYBUG_EXTENSION_CACHE_VERSIONS, ["0.19.0"]);
    assert_eq!(
        extension_dir(Path::new("cache"), "0.19.0", "osx_arm64", "json"),
        PathBuf::from("cache/.lbdb/extension/0.19.0/osx_arm64/json")
    );
}

#[test]
fn bundled_extension_archives_decompress_before_cache_seed() {
    for extension in ["json", "fts"] {
        let bytes = bundled_extension_bytes(extension).unwrap();
        #[cfg(all(
            target_os = "windows",
            target_arch = "x86_64",
            feature = "bundled-windows-extensions"
        ))]
        assert!(bytes.is_some(), "{extension} extension should be bundled");
        let Some(bytes) = bytes else {
            continue;
        };
        assert!(bytes.len() > 500_000, "{extension} extension is truncated");
    }
}

#[test]
fn extensions_preserve_install_order() {
    assert_eq!(selected(true), ["json", "fts"]);
    assert_eq!(selected(false), ["json"]);
}
