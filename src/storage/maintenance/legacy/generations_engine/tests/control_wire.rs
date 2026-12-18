use super::*;
use crate::storage::locks::FileIdentity;

#[test]
fn native_control_preserves_its_published_layout() {
    let source = checkpoint();
    let mut member = [0; 128];
    let name = b"gen-legacy-007";
    member[..name.len()].copy_from_slice(name);
    let control = Control {
        mode: LegacyNativeScope::ManagedGeneration,
        stage: UNLINK,
        cache_started: true,
        index: 7,
        source: LegacyClosedVersion::decode_checkpoint(&source).unwrap(),
        member,
        member_len: name.len() as u8,
        offset: 8192,
        frame: [0xa1; 32],
        key: [0xb2; 32],
        stamp: None,
        digest: [0xc3; 32],
        parent: Some(FileIdentity::from_fixed_words(33, 44)),
        directory: None,
        cursor: [0xd4; crate::storage::maintenance::legacy::stream::CURSOR_BYTES],
    };
    let image = control.encode();
    assert_eq!(&image[16..528], &source);
    assert_eq!(
        &image[2016..],
        &[
            0xcc, 0x50, 0xdd, 0x18, 0xb4, 0x77, 0x1e, 0x14, 0x02, 0x4c, 0xf4, 0x9a, 0x5f, 0x46,
            0xe2, 0xf4, 0x55, 0xe0, 0x5d, 0xb2, 0x5a, 0xed, 0x94, 0xc8, 0x5b, 0x72, 0xf8, 0x53,
            0xf5, 0x7e, 0xa8, 0x0c
        ]
    );
    assert_eq!(Control::decode(&image).unwrap().encode(), image);

    let mut reserved = image;
    reserved[14] = 1;
    crate::storage::maintenance::legacy::guard::checksum(&mut reserved);
    assert!(
        Control::decode(&reserved).is_err(),
        "reserved control bytes must remain zero"
    );

    let mut padded = image;
    padded[528 + name.len()] = b'x';
    crate::storage::maintenance::legacy::guard::checksum(&mut padded);
    assert!(
        Control::decode(&padded).is_err(),
        "the unused member suffix must remain zero"
    );
}

pub(super) fn checkpoint() -> [u8; 512] {
    let mut bytes = [0; 512];
    bytes[..8].copy_from_slice(b"CGLGCV01");
    bytes[8] = 2;
    write_words(&mut bytes[16..64], &[11, 21, 12, 22, 13, 23]);
    bytes[64..96].fill(0x19);
    bytes[96..104].copy_from_slice(&18u64.to_le_bytes());
    bytes[104..136].fill(0x51);
    write_words(&mut bytes[136..152], &[14, 24]);
    write_words(&mut bytes[312..328], &[15, 25]);
    crate::storage::maintenance::legacy::guard::checksum(&mut bytes);
    bytes
}

fn write_words(bytes: &mut [u8], words: &[u64]) {
    for (word, field) in words.iter().zip(bytes.as_chunks_mut::<8>().0.iter_mut()) {
        field.copy_from_slice(&word.to_le_bytes());
    }
}
