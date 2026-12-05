//! Shared accounting for requested allocation layouts and cooperative mutation grants.
mod account;
mod bytes;
mod grant;
mod memory_box;

pub(crate) use self::account::{CleanupMemory, MemoryReservation};
pub(crate) use self::bytes::ReservedBytes;
pub(crate) use self::grant::{GrantExhausted, MutationGrant};
pub(crate) use self::memory_box::MemoryBox;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ResourceLimit {
    ArithmeticOverflow,
    CeilingExceeded,
    AllocationFailed,
}

#[cfg(test)]
mod tests;
