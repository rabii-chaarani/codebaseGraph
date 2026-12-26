use super::*;
#[test]
fn sha1_decoded_native_and_json_match_actual_stable_id_digest() {
    let memory = CleanupMemory::new(32768).unwrap();
    let expected = [
        0xa9, 0x99, 0x3e, 0x36, 0x47, 0x06, 0x81, 0x6a, 0xba, 0x3e, 0x25, 0x71, 0x78, 0x50, 0xc2,
        0x6c, 0x9c, 0xd0, 0xd8, 0x9d,
    ];
    assert_eq!(
        key_sha1_prefix20(
            &b"abc"[..],
            Span { start: 0, end: 3 },
            KeyEncoding::NativeUtf8,
            &memory
        )
        .unwrap(),
        expected
    );
    let quoted = br#""a\u0062c""#;
    assert_eq!(
        key_sha1_prefix20(
            &quoted[..],
            Span {
                start: 0,
                end: quoted.len() as u64
            },
            KeyEncoding::JsonDecoded,
            &memory
        )
        .unwrap(),
        expected
    );
}
#[test]
fn projected_key_never_truncates_or_skips_invalid_suffix() {
    let memory = CleanupMemory::new(32768).unwrap();
    let json = br#""a\u0062c""#;
    let mut out = [0; 3];
    assert_eq!(
        copy_decoded_key(
            &json[..],
            Span {
                start: 0,
                end: json.len() as u64
            },
            KeyEncoding::JsonDecoded,
            &mut out,
            &memory
        )
        .unwrap(),
        3
    );
    assert_eq!(&out, b"abc");
    let mut tiny = [0; 1];
    assert_eq!(
        copy_decoded_key(
            &json[..],
            Span {
                start: 0,
                end: json.len() as u64
            },
            KeyEncoding::JsonDecoded,
            &mut tiny,
            &memory
        ),
        Err(ValidationIssue::Schema)
    );
    let bad = b"\"ab\xff\"";
    assert_eq!(
        copy_decoded_key(
            &bad[..],
            Span {
                start: 0,
                end: bad.len() as u64
            },
            KeyEncoding::JsonDecoded,
            &mut tiny,
            &memory
        ),
        Err(ValidationIssue::NonProducer)
    );
}
