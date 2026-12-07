use super::Rename;
use crate::storage::locks::RootedDirectory;
use std::os::windows::io::AsRawHandle;

impl Rename {
    pub(in crate::storage::locks::rooted::namespace::mutation::rename::windows) fn new(
        destination: &RootedDirectory,
        target: &[u8],
    ) -> Self {
        let mut rename = Self {
            flags: 0,
            root: destination.directory.as_raw_handle(),
            length: (target.len() * 2) as u32,
            name: [0; 256],
        };
        for (out, byte) in rename.name.iter_mut().zip(target) {
            *out = u16::from(*byte);
        }

        rename
    }
}
