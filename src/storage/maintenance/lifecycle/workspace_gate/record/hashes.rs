pub(super) fn read<const N: usize>(bytes: &[u8], start: usize) -> [[u8; 32]; N] {
    std::array::from_fn(|index| {
        bytes[start + index * 32..start + (index + 1) * 32]
            .try_into()
            .unwrap()
    })
}

pub(super) fn write<const N: usize>(target: &mut [u8], values: [[u8; 32]; N]) {
    for (chunk, value) in target.as_chunks_mut::<32>().0.iter_mut().zip(values) {
        chunk.copy_from_slice(&value);
    }
}
