#[path = "rss/allocator.rs"]
mod allocator;
#[path = "rss/native.rs"]
mod native;
use allocator::release_unused_platform_allocator_pages;
pub(crate) use native::sample_process_rss;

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
