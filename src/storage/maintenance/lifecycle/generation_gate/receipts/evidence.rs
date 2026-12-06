use super::closed::ClosedReceipts;

/// A verified receipt pair and the specific proof fingerprint being retired.
#[derive(Clone, Copy)]
pub(crate) struct RemovalEvidence<'a> {
    pub(crate) records: &'a ClosedReceipts,
    pub(crate) proof_digest: [u8; 32],
}
