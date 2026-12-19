#[cfg_attr(target_os = "macos", path = "mac.rs")]
#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(target_os = "linux", path = "linux.rs")]
#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
mod platform;
#[cfg(any(target_os = "macos", windows, target_os = "linux"))]
pub(crate) use platform::sample_process_rss;

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
pub(crate) fn sample_process_rss(_pid: u32) -> std::io::Result<u64> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "RSS sampling is unsupported on this platform",
    ))
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn linux_memory_field_rejects_missing_pss() {
    assert!(platform::parse_kib_field("VmRSS: 10 kB", "Pss:").is_err());
}
