#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub(super) fn bundled_extension_xz(extension: &str) -> Option<&'static [u8]> {
    match extension {
        "json" => Some(include_bytes!(
            "../../../assets/ladybug-extensions/0.19.0/osx_arm64/json/libjson.lbug_extension.xz"
        )),
        "fts" => Some(include_bytes!(
            "../../../assets/ladybug-extensions/0.19.0/osx_arm64/fts/libfts.lbug_extension.xz"
        )),
        _ => None,
    }
}

#[cfg(all(
    target_os = "windows",
    target_arch = "x86_64",
    feature = "bundled-windows-extensions"
))]
pub(super) fn bundled_extension_xz(extension: &str) -> Option<&'static [u8]> {
    match extension {
        "json" => Some(include_bytes!(
            "../../../assets/ladybug-extensions/0.19.0/win_amd64/json/libjson.lbug_extension.xz"
        )),
        "fts" => Some(include_bytes!(
            "../../../assets/ladybug-extensions/0.19.0/win_amd64/fts/libfts.lbug_extension.xz"
        )),
        _ => None,
    }
}

#[cfg(not(any(
    all(target_os = "macos", target_arch = "aarch64"),
    all(
        target_os = "windows",
        target_arch = "x86_64",
        feature = "bundled-windows-extensions"
    )
)))]
pub(super) fn bundled_extension_xz(_extension: &str) -> Option<&'static [u8]> {
    None
}
pub(super) fn ladybug_platform() -> Option<&'static str> {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("osx_arm64")
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some("win_amd64")
    } else {
        None
    }
}

#[cfg(windows)]
pub(super) const HOME_VARIABLE: &str = "USERPROFILE";
#[cfg(not(windows))]
pub(super) const HOME_VARIABLE: &str = "HOME";
