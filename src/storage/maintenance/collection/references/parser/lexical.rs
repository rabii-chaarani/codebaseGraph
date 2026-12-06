pub(super) mod literal;
mod token;

use super::{state::Parser, ReferenceIssue};
use {
    crate::storage::maintenance::collection::json::JsonToken,
    crate::storage::maintenance::collection::json::TokenKind,
    crate::storage::maintenance::inspection::validation::Span,
};
