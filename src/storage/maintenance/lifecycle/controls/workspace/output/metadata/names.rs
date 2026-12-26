use std::path::Path;

/// ASCII control basename stored inline for the entire creation event.
/// The length delimits the intended name from its zero-filled tail.
#[derive(Clone, Copy)]
pub(super) struct ControlName {
    bytes: [u8; 255],
    len: u8,
}

impl ControlName {
    pub(super) fn as_bytes(&self) -> &[u8] {
        &self.bytes[..usize::from(self.len)]
    }
}

pub(super) fn parse(path: &Path) -> Option<ControlName> {
    let name = path.file_name()?.to_str()?;
    if name.is_empty() || !name.is_ascii() || name.len() > 255 {
        return None;
    }
    let mut bytes = [0; 255];
    bytes[..name.len()].copy_from_slice(name.as_bytes());
    Some(ControlName {
        bytes,
        len: name.len() as u8,
    })
}
