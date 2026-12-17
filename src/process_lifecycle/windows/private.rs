use super::*;
pub(in crate::process_lifecycle) fn create_private_dir(path: &Path) -> Result<(), String> {
    let path = filesystem_path(path)?;
    let security = owner_security()?;
    if unsafe { CreateDirectoryW(path.as_ptr(), &security.attributes()) } == 0 {
        return Err(last("create private lifecycle directory"));
    }
    Ok(())
}
pub(in crate::process_lifecycle) fn create_private_file(path: &Path) -> Result<File, String> {
    let path = filesystem_path(path)?;
    let security = owner_security()?;
    let handle = Handle::checked(unsafe {
        CreateFileW(
            path.as_ptr(),
            GENERIC_READ | GENERIC_WRITE,
            0,
            &security.attributes(),
            CREATE_NEW,
            FILE_ATTRIBUTE_NORMAL,
            null_mut(),
        )
    })?;
    let file = unsafe { File::from_raw_handle(handle.0) };
    std::mem::forget(handle);
    Ok(file)
}
