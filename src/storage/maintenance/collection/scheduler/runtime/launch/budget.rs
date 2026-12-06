use std::alloc::Layout;
use std::sync::Arc;

use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryReservation,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

use super::super::super::shared::Shared;
use super::super::super::worker::THREAD_STACK;
use super::super::super::MaintenanceAdmission;
use super::super::{MaintenanceRuntime, StartError};

// Requested-layout allowance, not allocator slack/RSS. Rust 1.96 std/thread
// lifecycle.rs allocates Packet, rust_start and ThreadInit, and thread.rs owns
// the Thread handle. The native allocation probe observed <256 bytes beyond
// Shared/captures without a name; reserve 4 KiB for those fixed blocks and
// platform hooks/TLS scaffolding. Closure layout/padding is charged separately.
// Toolchain/platform qualification must rerun the instrumented boundary probe.
const THREAD_STARTUP_ALLOWANCE: usize = 4096;

pub(super) fn reserve<A: MaintenanceAdmission, D, F>(
    memory: &CleanupMemory,
) -> Result<MemoryReservation, StartError> {
    // The account predates every control allocation. Fixed copy snapshots
    // avoid an uncharged protocol DTO clone on health's request thread.

    let arc_layout = extend::<[usize; 2], Shared<A>>()?;
    // Account for the boxed factory and the fixed capture sent to the thread.
    let factory_layout = Layout::new::<F>();
    let capture_layout = extend::<Arc<Shared<A>>, Box<F>>()?;
    let layouts = [
        arc_layout.size(),
        THREAD_STACK,
        THREAD_STARTUP_ALLOWANCE,
        factory_layout.size(),
        capture_layout.size(),
        capture_layout.align() - 1,
        std::mem::size_of::<D>(),
        std::mem::size_of::<Arc<Shared<A>>>(),
        std::mem::size_of::<MaintenanceRuntime<A>>(),
    ];
    let charge = layouts
        .into_iter()
        .try_fold(0, usize::checked_add)
        .ok_or(StartError::ResourceLimit(ResourceLimit::ArithmeticOverflow))?;
    memory.reserve(charge).map_err(StartError::ResourceLimit)
}

fn extend<T, U>() -> Result<Layout, StartError> {
    Layout::new::<T>()
        .extend(Layout::new::<U>())
        .map(|(layout, _)| layout.pad_to_align())
        .map_err(|_| StartError::ResourceLimit(ResourceLimit::ArithmeticOverflow))
}
