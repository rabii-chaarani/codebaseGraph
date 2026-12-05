mod digest;
mod output;

use sha2::Sha256;

pub(super) struct DecodedString {
    hash: Sha256,
    len: u64,
    producer_escapes: bool,
}
