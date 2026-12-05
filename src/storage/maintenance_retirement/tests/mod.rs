use super::*;
#[test]
fn direct_marker_fixed_slots_preserve_full_native_pair_identity() {
    let a = DirectLayout::new("/a/db.ldb", "/a/manifest.json");
    let b = DirectLayout::new("/a/db.ldb", "/b/manifest.json");
    let (an, ak) = component(&a);
    let (bn, bk) = component(&b);
    assert_ne!(an, bn);
    assert_ne!(ak, bk);
    assert!(an.len() <= 255);
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let p = std::path::PathBuf::from(std::ffi::OsString::from_vec(b"/a/db\xff.ldb".to_vec()));
        let q = std::path::PathBuf::from(std::ffi::OsString::from_vec(b"/a/db\xfe.ldb".to_vec()));
        assert_ne!(
            component(&DirectLayout::new(p, "/a/manifest.json")).1,
            component(&DirectLayout::new(q, "/a/manifest.json")).1
        );
    }
}
#[test]
fn direct_marker_record_generation_and_corruption_are_checked() {
    let id = FileIdentity::from_fixed_words(1, 2);
    let header = Header {
        root: id,
        writer: id,
        control: id,
        key: [b'a'; 64],
        nonce: [3; 32],
    };
    let record = Record {
        phase: Phase::Active,
        generation: 7,
        database: id,
        manifest: id,
        incarnation: [4; 32],
    };
    let bytes = encode_record(header, record);
    let read = decode_record(header, &bytes).unwrap();
    assert_eq!(read.generation, 7);
    assert_eq!(read.database, id);
    let mut bad = bytes;
    bad[16] ^= 1;
    assert!(decode_record(header, &bad).is_none());
}
