use super::{classify, statement_phases, DatabaseStatementPhases};

#[test]
fn classifies_fts_indexes_after_copy_without_reordering_each_phase() {
    let statements = vec![
        "INSTALL json".to_string(),
        "  call create_fts_index('File', 'files', ['label'])".to_string(),
        "LOAD json".to_string(),
        "CREATE NODE TABLE `File` (`id` STRING PRIMARY KEY)".to_string(),
        "CALL CREATE_FTS_INDEX('Symbol', 'symbols', ['label'])".to_string(),
    ];

    assert_eq!(
        statement_phases(true, &statements),
        DatabaseStatementPhases {
            pre_copy: vec![
                "INSTALL json",
                "LOAD json",
                "CREATE NODE TABLE `File` (`id` STRING PRIMARY KEY)",
            ],
            post_copy: vec![
                "  call create_fts_index('File', 'files', ['label'])",
                "CALL CREATE_FTS_INDEX('Symbol', 'symbols', ['label'])",
            ],
        }
    );
}

#[test]
fn extension_setup_is_always_pre_copy() {
    assert_eq!(
        statement_phases(true, &[]),
        DatabaseStatementPhases {
            pre_copy: vec!["INSTALL json", "LOAD json", "INSTALL fts", "LOAD fts"],
            post_copy: Vec::new(),
        }
    );
}

#[test]
fn disabled_fts_filters_provided_extension_and_index_statements() {
    let statements = vec![
        "INSTALL json".to_string(),
        " INSTALL fts; ".to_string(),
        "LOAD fts;".to_string(),
        "CREATE NODE TABLE `File` (`id` STRING PRIMARY KEY)".to_string(),
        "CALL CREATE_FTS_INDEX('File', 'files', ['label'])".to_string(),
    ];

    assert_eq!(
        statement_phases(false, &statements),
        DatabaseStatementPhases {
            pre_copy: vec![
                "INSTALL json",
                "CREATE NODE TABLE `File` (`id` STRING PRIMARY KEY)",
            ],
            post_copy: Vec::new(),
        }
    );
}

#[test]
fn fts_setup_ignores_case_and_trailing_space() {
    assert!(classify::is_fts_statement(" load FTS ; "));
}
