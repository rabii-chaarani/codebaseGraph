mod access;
mod handle;

use super::{io, File, RelativeOpen};
use std::os::windows::io::AsRawHandle;
use windows_sys::{
    Wdk::Foundation::OBJECT_ATTRIBUTES,
    Win32::Foundation::{OBJ_CASE_INSENSITIVE, UNICODE_STRING},
};

pub(super) fn open(parent: &File, name: &[u8], options: RelativeOpen) -> io::Result<File> {
    let name = std::str::from_utf8(name).map_err(|_| io::ErrorKind::InvalidInput)?;
    let mut native = [0u16; 256];
    let mut length = 0;
    for (out, unit) in native.iter_mut().zip(name.encode_utf16()) {
        *out = unit;
        length += 2;
    }
    let mut unicode = UNICODE_STRING {
        Length: length,
        MaximumLength: length,
        Buffer: native.as_mut_ptr(),
    };
    let attributes = relative_attributes(parent, &mut unicode);
    handle::open(&attributes, options)
}

fn relative_attributes(parent: &File, unicode: &mut UNICODE_STRING) -> OBJECT_ATTRIBUTES {
    OBJECT_ATTRIBUTES {
        Length: std::mem::size_of::<OBJECT_ATTRIBUTES>() as u32,
        RootDirectory: parent.as_raw_handle(),
        ObjectName: unicode,
        Attributes: OBJ_CASE_INSENSITIVE,
        SecurityDescriptor: std::ptr::null_mut(),
        SecurityQualityOfService: std::ptr::null_mut(),
    }
}
