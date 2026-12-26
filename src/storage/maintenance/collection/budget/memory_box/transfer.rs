use super::MemoryBox;
use std::alloc::{dealloc, Layout};

impl<T> MemoryBox<T> {
    /// Move the actual owned value into its next owner without cloning handles.
    /// Call only off authority; a retained destination needs its own accounting.
    #[inline(never)]
    pub(crate) fn into_inner(self) -> T {
        let owner = std::mem::ManuallyDrop::new(self);
        // SAFETY: consuming the sole owner transfers the initialized T once;
        // ManuallyDrop prevents the old pointee destructor from running.
        let value = unsafe { owner.pointer.as_ptr().read() };
        let layout = Layout::new::<T>();
        if layout.size() != 0 {
            // SAFETY: the moved allocation uses its exact original layout.
            unsafe { dealloc(owner.pointer.as_ptr().cast(), layout) };
        }
        // SAFETY: this field has not been moved or dropped. Release it once,
        // after deallocation, while T now belongs exclusively to the caller.
        drop(unsafe { std::ptr::read(&owner._reservation) });
        value
    }
}
impl<T> MemoryBox<std::mem::MaybeUninit<T>> {
    /// # Safety
    /// Every field of T must be initialized with its valid unique owned value.
    /// No alias may retain ownership of a field transferred into this storage.
    pub(crate) unsafe fn assume_init(self) -> MemoryBox<T> {
        let owner = std::mem::ManuallyDrop::new(self);
        MemoryBox {
            pointer: owner.pointer.cast(),
            // SAFETY: consumes the sole reservation without dropping it twice.
            _reservation: unsafe { std::ptr::read(&owner._reservation) },
        }
    }
}
