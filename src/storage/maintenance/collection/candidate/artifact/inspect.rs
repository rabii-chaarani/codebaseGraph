mod digest;
mod origin;
mod schema;

use super::super::RootedDirectory;
use std::fs::File;

pub(super) use digest::receipt_digest;
pub(super) use origin::validate_origin;

pub(super) struct OriginValidation<'a> {
    pub(super) incomplete: bool,
    pub(super) detached: bool,
    pub(super) cancel: &'a dyn Fn() -> bool,
}
