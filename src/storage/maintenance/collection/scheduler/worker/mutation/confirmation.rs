use crate::storage::maintenance::lifecycle::admission::LegacyConfirmationSource;

use super::super::super::TargetBinding;

mod access;

/// A borrowed, one-use operator demand captured only by the post-permit
/// mailbox gate. Neither a bool nor stored options can construct this token.
/// Source/version evidence remains in the separately rechecked preparation.
pub(crate) struct LegacyQuiescenceConfirmation<'a> {
    binding: &'a TargetBinding,
    generation: &'a u64,
    source: Option<LegacyConfirmationSource>,
    _same_thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
