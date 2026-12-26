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

#[test]
fn encoded_keys_validate_surrogates_across_positioned_reads() {
    let memory = CleanupMemory::new(32768).unwrap();
    let mut native = vec![b'a'; 254];
    native.extend_from_slice("😀".as_bytes());
    let mut json = vec![b'"'];
    json.extend(std::iter::repeat_n(b'a', 254));
    let escape_offset = json.len();
    json.extend_from_slice(br#"\uD83D\uDE00""#);
    let native_span = Span {
        start: 0,
        end: native.len() as u64,
    };
    let json_span = Span {
        start: 0,
        end: json.len() as u64,
    };
    assert_eq!(
        compare_native_json(
            native.as_slice(),
            native_span,
            json.as_slice(),
            json_span,
            &memory
        ),
        Ok(Ordering::Equal)
    );
    json[escape_offset + 8..escape_offset + 12].copy_from_slice(b"0041");
    assert_eq!(
        compare_native_json(
            native.as_slice(),
            native_span,
            json.as_slice(),
            json_span,
            &memory
        ),
        Err(ValidationIssue::NonProducer)
    );
}
