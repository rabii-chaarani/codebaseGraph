use super::number::{get64, put64};
use crate::storage::locks::FileIdentity;

pub(in crate::storage::maintenance::legacy::staging) fn put_id(out: &mut [u8], id: FileIdentity) {
    let (a, b) = id.fixed_words();
    put64(out, a);
    put64(&mut out[8..], b);
}
pub(in crate::storage::maintenance::legacy::staging) fn get_id(bytes: &[u8]) -> FileIdentity {
    FileIdentity::from_fixed_words(get64(bytes), get64(&bytes[8..]))
}
