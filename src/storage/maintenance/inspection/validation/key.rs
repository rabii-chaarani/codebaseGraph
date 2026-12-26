pub(super) mod compare;
pub(super) mod copy;
pub(super) mod decoder;
pub(super) mod hash;
pub(super) mod producer;

trait KeyBytes {
    fn next_key_byte(
        &mut self,
    ) -> Result<Option<u8>, crate::storage::maintenance::inspection::validation::ValidationIssue>;
}
