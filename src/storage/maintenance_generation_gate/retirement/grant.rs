use crate::error::NativeError;
use crate::storage::maintenance_budget::GrantExhausted;

pub(in crate::storage::maintenance_generation_gate) fn grant_error(
    _: GrantExhausted,
) -> NativeError {
    NativeError::InvalidInput("generation_mutation_grant_exhausted".into())
}
