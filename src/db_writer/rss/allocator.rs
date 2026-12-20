#[cfg(target_os = "macos")]
pub(super) fn release_unused_platform_allocator_pages() -> u64 {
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
pub(super) fn release_unused_platform_allocator_pages() -> u64 {
    // SAFETY: `malloc_trim(0)` operates on the process allocator and retains no
    // caller-owned pointers. Its return value only reports whether memory was
    // released, not the number of bytes.
    u64::from(unsafe { libc::malloc_trim(0) } != 0)
}

#[cfg(not(any(target_os = "macos", all(target_os = "linux", target_env = "gnu"))))]
pub(super) fn release_unused_platform_allocator_pages() -> u64 {
    0
}
