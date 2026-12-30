use crate::{
    error::NativeError,
    storage::locks::{path_identity, RootedDirectory},
};
use sha2::{Digest, Sha256};
use std::{
    io::{self, Read},
    path::Path,
};

pub(crate) struct Sources(RootedDirectory);
const MAX: usize = 64 << 20;

impl Sources {
    pub fn open(root: &Path) -> Result<Self, NativeError> {
        Ok(Self(RootedDirectory::open_readonly_root(
            root,
            path_identity(root)?,
        )?))
    }
    /// None denotes a changed hash. The bytes are never reopened for parsing.
    pub fn verified(
        &self,
        path: &str,
        hash: [u8; 32],
        stop: impl Fn() -> bool,
    ) -> io::Result<Option<Vec<u8>>> {
        let mut file = self.0.source_file(path)?;
        let mut bytes = Vec::new();
        let mut buffer = [0; 16384];
        let mut digest = Sha256::new();
        loop {
            if stop() {
                return Err(io::ErrorKind::Interrupted.into());
            }
            let count = file.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            if bytes.len() + count > MAX {
                return Err(io::ErrorKind::InvalidData.into());
            }
            digest.update(&buffer[..count]);
            bytes.extend_from_slice(&buffer[..count]);
        }
        Ok((digest.finalize()[..] == hash).then_some(bytes))
    }
}
