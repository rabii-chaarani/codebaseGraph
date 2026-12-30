mod sha1;
pub(crate) use sha1::compress_block;

#[cfg(test)]
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::fs::File;
mod file;
pub(crate) use file::digest_file;

pub fn sha256_file(path: &std::path::Path) -> Result<String, std::io::Error> {
    digest_file(File::open(path)?, &|| false)
}

#[cfg(test)]
pub fn partition_id(path: &str) -> String {
    sha1_prefix_hex(path.as_bytes())
}

#[cfg(test)]
pub(crate) fn sha1_prefix_hex(bytes: &[u8]) -> String {
    let digest = sha1::digest(bytes);
    hex_lower(&digest[..10])
}

pub(crate) fn hex_lower(bytes: &[u8]) -> String {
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

mod search;
pub(crate) use search::search_checksum;
