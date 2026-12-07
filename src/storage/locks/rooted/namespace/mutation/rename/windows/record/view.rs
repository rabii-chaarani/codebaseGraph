use super::Rename;

impl Rename {
    pub(in crate::storage::locks::rooted::namespace::mutation::rename::windows) fn as_ptr(
        &self,
    ) -> *const std::ffi::c_void {
        std::ptr::from_ref(self).cast()
    }

    pub(in crate::storage::locks::rooted::namespace::mutation::rename::windows) fn bytes_used(
        &self,
    ) -> u32 {
        std::mem::offset_of!(Rename, name) as u32 + self.length
    }
}
