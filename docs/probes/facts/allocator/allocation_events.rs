use super::ObservedAllocator;
use crate::watch::{inspect_charge, FAIL_NEXT};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::Ordering;
unsafe impl GlobalAlloc for ObservedAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if FAIL_NEXT.swap(false, Ordering::SeqCst) {
            return std::ptr::null_mut();
        }
        inspect_charge(layout, true);
        System.alloc(layout)
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if FAIL_NEXT.swap(false, Ordering::SeqCst) {
            return std::ptr::null_mut();
        }
        inspect_charge(layout, true);
        System.alloc_zeroed(layout)
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        inspect_charge(layout, false);
        System.dealloc(pointer, layout)
    }
}
