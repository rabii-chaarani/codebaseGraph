use super::LegacyClosedVersion;
use crate::storage::maintenance::legacy::guard::checksum;

#[test]
fn legacy_closed_version_preserves_checkpoint_and_digest_bytes() {
    let persisted = checkpoint(2, 18);
    let version = LegacyClosedVersion::decode_checkpoint(&persisted).unwrap();
    let mut encoded = [0xff; 512];
    version.encode_checkpoint(&mut encoded);
    assert_eq!(encoded, persisted);
    assert_eq!(
        version.context_digest(),
        [
            0x85, 0x57, 0xe6, 0xc9, 0xca, 0x34, 0x77, 0xa0, 0xac, 0xcf, 0x63, 0x4b, 0xe8, 0x53,
            0x3c, 0x8e, 0x2b, 0x4b, 0x8c, 0x07, 0x52, 0x2e, 0x2f, 0xcd, 0x7e, 0xbf, 0x4b, 0x00,
            0x7b, 0x4b, 0xa0, 0x17,
        ]
    );

    let mut unexpected_manifest = persisted;
    unexpected_manifest[232] = 1;
    checksum(&mut unexpected_manifest);
    assert!(LegacyClosedVersion::decode_checkpoint(&unexpected_manifest).is_err());
}

#[test]
fn legacy_closed_version_links_the_same_job_across_retirement() {
    let read = |phase, version| {
        LegacyClosedVersion::decode_checkpoint(&checkpoint(phase, version)).unwrap()
    };
    let preparing = read(1, 17);
    let retiring = read(2, 18);
    let removed = read(3, 19);
    assert!(retiring.same_job_source(&preparing));
    assert!(removed.same_job_source(&preparing));
    assert!(removed.same_job_source(&retiring));
    assert!(!read(3, 20).same_job_source(&preparing));
    assert!(!read(2, 1).same_job_source(&read(1, u64::MAX)));
    let mut different_job = checkpoint(3, 19);
    different_job[104] = 0x52;
    checksum(&mut different_job);
    assert!(!LegacyClosedVersion::decode_checkpoint(&different_job)
        .unwrap()
        .same_job_source(&preparing));
}

fn checkpoint(phase: u8, version: u64) -> [u8; 512] {
    let mut bytes = [0; 512];
    bytes[..8].copy_from_slice(b"CGLGCV01");
    bytes[8] = phase;
    bytes[9] = 1;
    write_words(&mut bytes[16..64], &[11, 21, 12, 22, 13, 23]);
    bytes[64..96].fill(0x19);
    bytes[96..104].copy_from_slice(&version.to_le_bytes());
    bytes[104..136].fill(0x51);
    write_words(&mut bytes[136..152], &[14, 24]);
    write_words(
        &mut bytes[152..232],
        &[1, 101, 201, 0, 8192, 1, 1, 10, 2, 20],
    );
    write_words(&mut bytes[312..328], &[15, 25]);
    checksum(&mut bytes);
    bytes
}

fn write_words(bytes: &mut [u8], words: &[u64]) {
    assert_eq!(bytes.len(), words.len() * 8);
    for (word, chunk) in words.iter().zip(bytes.as_chunks_mut::<8>().0.iter_mut()) {
        chunk.copy_from_slice(&word.to_le_bytes());
    }
}
