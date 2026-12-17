pub fn candidates(seed: &[u8], index: usize) -> Vec<Vec<u8>> {
    let mutations = b"[]{}:,\"\\0ntf.e-+ \n\r\t";
    let mut candidates = Vec::new();
    if index < seed.len() {
        let mut missing = seed.to_vec();
        missing.remove(index);
        candidates.push(missing);
        for byte in mutations {
            let mut swapped = seed.to_vec();
            swapped[index] = *byte;
            candidates.push(swapped);
        }
    }
    for byte in mutations {
        let mut inserted = seed.to_vec();
        inserted.insert(index, *byte);
        candidates.push(inserted);
    }
    candidates
}
#[test]
fn includes_last_insertion_without_out_of_range_deletion() {
    let options = candidates(b"0", 1);
    assert_eq!(options.len(), 20);
    assert!(options
        .iter()
        .all(|bytes| bytes.len() == 2 && bytes[0] == b'0'));
}
