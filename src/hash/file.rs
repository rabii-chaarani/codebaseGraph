use super::{hex_lower, File};
use sha2::{Digest, Sha256};
use std::io::{BufReader, Read};

const HASH_BUFFER_SIZE: usize = 1024 * 1024;

pub(crate) fn digest_file(file: File, cancelled: &dyn Fn() -> bool) -> std::io::Result<String> {
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; HASH_BUFFER_SIZE];
    loop {
        if cancelled() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::Interrupted,
                "materialization_cancelled",
            ));
        }
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }
    let digest = hasher.finalize();
    Ok(hex_lower(digest.as_ref()))
}
