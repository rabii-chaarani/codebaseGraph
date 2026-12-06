mod next;
mod open;

use super::super::KeyBytes;
use super::{json::Decoded, native::NativeUtf8};
use crate::storage::maintenance::inspection::validation::{
    ByteSource, KeyEncoding, Span, ValidationIssue,
};

pub(in super::super) enum Input<'a, S: ByteSource + ?Sized> {
    Native(NativeUtf8<'a, S>),
    Json(Decoded<'a, S>),
}
