mod root;
mod selector;
mod view;

pub(super) use root::acquire_root;
pub(super) use selector::acquire_selector;

use super::super::super::{invalid, LockMode, Problem};
use super::super::PreparedPrivateMetadata;
use super::FixedLockedFile;

pub(super) enum Held<'a> {
    Owned(FixedLockedFile),
    Borrowed(&'a FixedLockedFile),
}
