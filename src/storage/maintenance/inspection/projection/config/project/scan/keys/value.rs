use super::{span, JsonToken};
use {
    crate::storage::maintenance::collection::json::TokenKind,
    crate::storage::maintenance::inspection::projection::ScalarProjection,
};

pub(in crate::storage::maintenance::inspection::projection::config::project::scan) fn scalar(
    token: JsonToken,
    numeric: Option<serde_json::Number>,
) -> ScalarProjection {
    match token.kind {
        TokenKind::Null => ScalarProjection::Null,
        TokenKind::String {
            key: false,
            decoded_len,
            ..
        } => ScalarProjection::String(span(token, decoded_len)),
        TokenKind::Number => ScalarProjection::Number {
            unsigned: numeric.as_ref().and_then(serde_json::Number::as_u64),
        },
        _ => ScalarProjection::Other,
    }
}
