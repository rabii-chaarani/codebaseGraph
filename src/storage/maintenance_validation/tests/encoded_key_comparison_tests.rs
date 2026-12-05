use super::*;
#[test]
fn encoded_keys_compare_all_modes_and_finish_invalid_suffixes() {
    let memory = CleanupMemory::new(32768).unwrap();
    for (left, le) in [
        (&b"abc"[..], KeyEncoding::NativeUtf8),
        (&br#""a\u0062c""#[..], KeyEncoding::JsonDecoded),
    ] {
        for (right, re) in [
            (&b"abc"[..], KeyEncoding::NativeUtf8),
            (&br#""abc""#[..], KeyEncoding::JsonDecoded),
        ] {
            assert_eq!(
                compare_encoded_keys(
                    left,
                    Span {
                        start: 0,
                        end: left.len() as u64
                    },
                    le,
                    right,
                    Span {
                        start: 0,
                        end: right.len() as u64
                    },
                    re,
                    &memory
                )
                .unwrap(),
                Ordering::Equal
            );
        }
    }
    let bad = &b"a\xff"[..];
    let right = &b"b"[..];
    assert_eq!(
        compare_encoded_keys(
            bad,
            Span {
                start: 0,
                end: bad.len() as u64
            },
            KeyEncoding::NativeUtf8,
            right,
            Span { start: 0, end: 1 },
            KeyEncoding::NativeUtf8,
            &memory
        ),
        Err(ValidationIssue::NonProducer)
    );
}
