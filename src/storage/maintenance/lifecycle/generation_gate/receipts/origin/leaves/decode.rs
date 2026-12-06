use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::leaves::BoundLeaf,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::leaves::PAYLOADS,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::leaves::SIZE,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::leaves::START,
};

mod entry;

pub(in crate::storage::maintenance::lifecycle::generation_gate::receipts::origin) fn decode(
    bytes: &[u8],
) -> Option<[Option<BoundLeaf>; PAYLOADS]> {
    let mut leaves = [None; PAYLOADS];
    for (index, leaf) in leaves.iter_mut().enumerate() {
        let start = START + index * SIZE;
        *leaf = entry::decode(&bytes[start..start + SIZE])?;
    }
    if leaves[..4].iter().any(Option::is_none) {
        return None;
    }
    let search = leaves[6..].iter().filter(|value| value.is_some()).count();
    (search == 0 || search == 6).then_some(leaves)
}
