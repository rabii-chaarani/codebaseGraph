#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut core::ffi::c_void;
    fn GetModuleFileNameW(module: *mut core::ffi::c_void, file: *mut u16, length: u32) -> u32;
}

pub fn loaded_modules() -> Result<(), Box<dyn std::error::Error>> {
    for name in [
        "lbug_shared.dll",
        "libssl-3-x64.dll",
        "libcrypto-3-x64.dll",
        "MSVCP140.dll",
        "VCRUNTIME140.dll",
        "VCRUNTIME140_1.dll",
    ] {
        let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let module = unsafe { GetModuleHandleW(wide.as_ptr()) };
        if module.is_null() {
            return Err(format!("expected loaded module absent: {name}").into());
        }
        let mut path = vec![0u16; 32768];
        let length =
            unsafe { GetModuleFileNameW(module, path.as_mut_ptr(), path.len() as u32) } as usize;
        if length == 0 || length >= path.len() {
            return Err(format!("module path query failed: {name}").into());
        }
        println!("MODULE {name} {}", String::from_utf16(&path[..length])?);
    }
    Ok(())
}
