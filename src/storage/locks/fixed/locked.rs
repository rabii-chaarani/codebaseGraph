mod acquire;
mod header;
mod matches;

#[cfg(test)]
pub(in crate::storage::locks) use self::header::matches_held_header;

use super::FixedControlError;
use crate::storage::locks::LockMode;
use std::fs::File;

/// Path-free fixed authority; cannot cross threads or survive as Send facts.
/// The handle is closed on every failed acquisition, error and unwind.
pub(crate) struct FixedLockedFile {
    file: File,
    mode: LockMode,
    _same_thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
