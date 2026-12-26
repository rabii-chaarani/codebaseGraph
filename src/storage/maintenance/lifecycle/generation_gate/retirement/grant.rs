use crate::error::NativeError;
use crate::storage::maintenance::collection::budget::GrantExhausted;

pub(in crate::storage::maintenance::lifecycle::generation_gate) fn grant_error(
    _: GrantExhausted,
) -> NativeError {
    NativeError::InvalidInput("generation_mutation_grant_exhausted".into())
}
