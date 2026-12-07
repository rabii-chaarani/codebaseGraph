use super::fields;
use crate::storage::maintenance::collection::json::TokenKind;
use crate::storage::maintenance::legacy::association::LegacyIssue;
use crate::storage::maintenance::legacy::association::Scanner;

const NAMES: [&str; 6] = [
    "schema_version",
    "ontology",
    "parser_version",
    "graph_build_digest",
    "search_backend",
    "files",
];
mod end;

pub(super) fn root(scanner: &mut Scanner<'_>) -> Result<fields::Fields, LegacyIssue> {
    let mut fields = fields::Fields::default();
    if scanner.token()?.kind != TokenKind::ObjectStart {
        return Err(LegacyIssue::Unknown);
    }
    loop {
        let key = scanner.token()?;
        if key.kind == TokenKind::ObjectEnd {
            break;
        }
        let index = scanner.field(key, &NAMES)?;
        let value = scanner.token()?;
        fields::record(scanner, &mut fields, index, value)?;
    }
    end::verify(scanner, &fields)?;
    Ok(fields)
}
