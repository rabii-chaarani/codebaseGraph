#[cfg(target_os = "macos")]
#[path = "rss/mac.rs"]
mod mac;
#[cfg(target_os = "macos")]
pub(crate) use mac::sample_process_rss;
#[cfg(windows)]
#[path = "rss/windows.rs"]
mod windows;
#[cfg(windows)]
pub(crate) use windows::sample_process_rss;
#[cfg(target_os = "linux")]
#[path = "rss/linux.rs"]
mod linux;
#[cfg(target_os = "linux")]
pub(crate) use linux::sample_process_rss;
/// Ask the Rust and platform allocators to return unused pages to the OS.
///
/// Materialization deliberately separates allocation-heavy Rust phases from
/// Ladybug database phases. Dropping the Rust collections is not sufficient on
/// every allocator: arenas may keep those free pages resident and make the next
/// isolated database child appear to exceed the combined memory budget. This
/// call is therefore made only at that coarse phase boundary, never on a hot
/// path.
pub(crate) fn release_unused_allocator_pages() -> u64 {
    // SAFETY: this is a process-wide mimalloc maintenance operation. It does
    // not invalidate live allocations and retains no caller-owned pointers.
    unsafe { libmimalloc_sys::mi_collect(true) };
    release_unused_platform_allocator_pages()
}

#[cfg(target_os = "macos")]
fn release_unused_platform_allocator_pages() -> u64 {
    unsafe extern "C" {
        fn malloc_zone_pressure_relief(
            zone: *mut libc::malloc_zone_t,
            goal: libc::size_t,
        ) -> libc::size_t;
    }

    // SAFETY: passing a null zone asks the system allocator to examine all
    // registered zones, and a zero goal requests maximal pressure relief. The
    // function does not retain the pointer and is thread-safe allocator API.
    unsafe { malloc_zone_pressure_relief(std::ptr::null_mut(), 0) as u64 }
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn release_unused_platform_allocator_pages() -> u64 {
    // SAFETY: `malloc_trim(0)` operates on the process allocator and retains no
    // caller-owned pointers. Its return value only reports whether memory was
    // released, not the number of bytes.
    u64::from(unsafe { libc::malloc_trim(0) } != 0)
}

#[cfg(not(any(target_os = "macos", all(target_os = "linux", target_env = "gnu"))))]
fn release_unused_platform_allocator_pages() -> u64 {
    0
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
pub(crate) fn sample_process_rss(_pid: u32) -> std::io::Result<u64> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "RSS sampling is unsupported on this platform",
    ))
}

#[cfg(test)]
mod tests {
    use super::{release_unused_allocator_pages, sample_process_rss};

    #[test]
    fn sampler_reports_current_process_memory_charge() {
        let rss = sample_process_rss(std::process::id()).expect("current RSS should be readable");
        assert!(rss > 0);
    }

    #[test]
    fn allocator_pressure_relief_is_safe_at_phase_boundaries() {
        let allocation = vec![0_u8; 1024 * 1024];
        assert_eq!(allocation.len(), 1024 * 1024);
        drop(allocation);

        let _released_bytes_or_status = release_unused_allocator_pages();
    }
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn linux_memory_field_rejects_missing_pss() {
    assert!(linux::parse_kib_field("VmRSS: 10 kB", "Pss:").is_err());
}
