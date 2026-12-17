mod sha1;

use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufReader, Read};

const HASH_BUFFER_SIZE: usize = 1024 * 1024;

pub fn sha256_file(path: &std::path::Path) -> Result<String, std::io::Error> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; HASH_BUFFER_SIZE];
    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }
    let digest = hasher.finalize();
    Ok(hex_lower(digest.as_ref()))
}

pub fn partition_id(path: &str) -> String {
    sha1_prefix_hex(path.as_bytes())
}

pub(crate) fn sha1_prefix_hex(bytes: &[u8]) -> String {
    let digest = sha1::digest(bytes);
    hex_lower(&digest[..10])
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(&mut output, "{byte:02x}").expect("writing to a String cannot fail");
    }
    output
}

#[cfg(test)]
fn sha256_hex(input: &[u8]) -> String {
    let digest = Sha256::digest(input);
    hex_lower(digest.as_ref())
}

#[cfg(test)]
mod tests;
