use crate::staging_writer::result::JsonInputs;

/// Statements and producer evidence stay in exactly the same ordinal order.
pub(super) struct Tables {
    pub inputs: JsonInputs,
    pub statements: Vec<String>,
    pub rows: usize,
    pub unique: usize,
}
pub(super) fn assembled(
    (statements, rows, inputs): (Vec<String>, usize, JsonInputs),
    unique: usize,
) -> Tables {
    Tables {
        statements,
        rows,
        inputs,
        unique,
    }
}
