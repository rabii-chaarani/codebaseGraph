use crate::storage::maintenance::collection::json::JsonToken;
use crate::storage::maintenance::inspection::validation::Span;

pub(in crate::storage::maintenance::legacy::association) fn span(t: JsonToken) -> Span {
    Span {
        start: t.start,
        end: t.end,
    }
}
