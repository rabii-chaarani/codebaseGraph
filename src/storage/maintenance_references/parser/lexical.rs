pub(super) mod literal;
mod token;

use super::{state::Parser, ReferenceIssue};
use crate::storage::{
    maintenance_json::{JsonToken, TokenKind},
    maintenance_validation::Span,
};
