use super::{json::Decoded, native::NativeUtf8};
use crate::storage::maintenance::inspection::validation::ByteSource;

pub(in crate::storage::maintenance::inspection::validation::key) fn paired_bytes<
    S: ByteSource + ?Sized,
>() -> Option<usize> {
    std::mem::size_of::<NativeUtf8<'_, S>>().checked_add(std::mem::size_of::<Decoded<'_, S>>())
}
