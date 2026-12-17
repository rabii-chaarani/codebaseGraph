use super::*;
/// Only this module constructs this token, after actual native readback and
/// required reconciliation/current-identity checks. Its borrows retain the
/// genuine publishing session writer and the verified generation reader.
pub(crate) struct NativeVerifiedGeneration<'a> {
    pub(super) session: &'a ManagedWriteSession,
    pub(super) store: &'a ManagedStore,
    pub(super) read: &'a ManagedReadSnapshot,
    pub(super) published: &'a str,
}
mod generation;
mod ownership;
