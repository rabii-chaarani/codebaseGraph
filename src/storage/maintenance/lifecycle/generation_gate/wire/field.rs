/// The codecs call this only on fixed-width fields of a size-checked record.
pub(in crate::storage::maintenance::lifecycle::generation_gate) fn field<const N: usize>(
    bytes: &[u8],
    offset: usize,
) -> [u8; N] {
    bytes[offset..offset + N]
        .try_into()
        .expect("fixed record field")
}
