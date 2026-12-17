use super::*;
impl Drop for SecurityDescriptor {
    fn drop(&mut self) {
        unsafe {
            LocalFree(self.0);
        }
    }
}
impl SecurityDescriptor {
    pub(super) fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.0,
            bInheritHandle: 0,
        }
    }
}
pub(super) fn owner_security() -> Result<SecurityDescriptor, String> {
    // OW is the owner-rights SID. P prevents inherited access grants.
    let sddl = wide(OsStr::new("D:P(A;;GA;;;OW)"))?;
    let mut raw = null_mut();
    if unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl.as_ptr(), 1, &mut raw, null_mut())
    } == 0
    {
        return Err(last("private lifecycle security"));
    }
    Ok(SecurityDescriptor(raw))
}
