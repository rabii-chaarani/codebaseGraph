pub(super) fn is_fts_statement(statement: &str) -> bool {
    let statement = statement.trim().trim_end_matches(';').trim_end();
    statement.eq_ignore_ascii_case("INSTALL fts")
        || statement.eq_ignore_ascii_case("LOAD fts")
        || is_post_copy_statement(statement)
}

pub(super) fn is_post_copy_statement(statement: &str) -> bool {
    statement
        .trim_start()
        .get(.."CALL CREATE_FTS_INDEX".len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("CALL CREATE_FTS_INDEX"))
}
