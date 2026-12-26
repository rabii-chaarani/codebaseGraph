use super::*;
#[test]
fn occurrence_term_rejects_invalid_utf8_and_oversized_terms() {
    assert!(codec::term(&mut &[0xff_u8][..], 1).is_err());
    assert!(codec::term(&mut &[][..], MAX_TERM_BYTES + 1).is_err());
}

#[test]
fn merge_width_is_bounded_at_both_ends() {
    assert_eq!(finish::fan_in(0), 2);
    assert_eq!(finish::fan_in(usize::MAX), MAX_MERGE_FAN_IN);
}

#[test]
fn posting_counts_repeated_terms_per_document() {
    let mut state = PostingState::default();
    let (mut l, mut p) = (Vec::new(), Vec::new());
    for id in [1, 1, 2] {
        state
            .accept(
                Occurrence {
                    term: "alpha".into(),
                    document_id: id,
                },
                &mut l,
                &mut p,
            )
            .unwrap();
    }
    assert_eq!(state.documents, 1);
    assert_eq!(state.frequency, 1);
    assert_eq!(&p[8..], &2_u32.to_le_bytes());
}

#[test]
fn document_counts_detect_token_overflow() {
    let mut counts = Counts {
        documents: 1,
        tokens: u64::MAX,
    };
    assert!(counts.add(1).is_err());
}

#[test]
fn empty_stem_defaults_to_table() {
    assert_eq!(crate::file_names::stage_file_stem("!?"), "table");
}
