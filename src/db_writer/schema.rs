#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct DatabaseStatementPhases<'a> {
    pub(super) pre_copy: Vec<&'a str>,
    pub(super) post_copy: Vec<&'a str>,
}

pub(super) fn statement_phases<'a>(
    include_fts: bool,
    provided: &'a [String],
) -> DatabaseStatementPhases<'a> {
    let mut phases = DatabaseStatementPhases::default();
    if provided.is_empty() {
        phases.pre_copy.extend(["INSTALL json", "LOAD json"]);
        if include_fts {
            phases.pre_copy.extend(["INSTALL fts", "LOAD fts"]);
        }
        return phases;
    }

    phases.pre_copy.reserve(provided.len());
    for statement in provided {
        if !include_fts && is_fts_statement(statement) {
            continue;
        }
        if is_post_copy_statement(statement) {
            phases.post_copy.push(statement);
        } else {
            phases.pre_copy.push(statement);
        }
    }
    phases
}

mod classify;
use classify::{is_fts_statement, is_post_copy_statement};
#[cfg(test)]
mod tests;
