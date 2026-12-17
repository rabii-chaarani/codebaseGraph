use super::{fs, WorkspaceControlFile};
use sha2::{Digest, Sha256};

pub(super) fn copy_and_hash(
    source: &mut fs::File,
    output: &mut WorkspaceControlFile,
) -> std::io::Result<(u64, String)> {
    use std::io::{ErrorKind, Read, Write};
    let mut buffer = [0u8; 8192];
    let mut digest = Sha256::new();
    let mut length = 0;
    loop {
        let count = match source.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        output.write_all(&buffer[..count])?;
        digest.update(&buffer[..count]);
        length += count as u64;
    }
    Ok((length, format!("{:x}", digest.finalize())))
}
