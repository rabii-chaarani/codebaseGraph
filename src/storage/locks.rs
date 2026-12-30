mod fixed;
mod identity;
pub(crate) mod identity_wire;
mod lease;
mod native_file;
mod native_lock;
pub(super) use native_lock::{try_acquire, LockAttempt};
mod rooted;
#[cfg(test)]
pub(crate) use lease::try_open_existing_shared_coordination;

pub(crate) use fixed::{
    open_fixed_control, read_fixed_control, FixedControlError, FixedControlKind,
    FixedControlProblem, FixedLockedFile,
};
pub(crate) use fixed::{scratch::FixedControlScratch, stamp::FixedFileStamp};
pub(crate) use identity::{
    directory_not_empty_error, file_identity, file_link_count, is_directory_not_empty,
    path_identity, FileIdentity,
};
pub(crate) use lease::coordination::{
    encode_coordination_incarnation, read_coordination_incarnation, COORDINATION_HEADER_BYTES,
};
pub(crate) use lease::{
    create_new_coordination_in, open_existing_exclusive, open_existing_shared_coordination,
    open_locked, open_shared_coordination, try_open_existing_locked, try_open_locked,
    try_open_locked_in_existing_parent, CoordinatorLease, LockMode, LockedFile, RefreshLease,
    RunLease, StateLease, WorkerLease, WriterLease,
};
pub(crate) use native_file::{
    created_file_nonce, read_fixed_range, replace_created_file_nonce, set_created_file_nonce,
    write_fixed_range,
};
#[cfg(test)]
pub(crate) use native_lock::is_lock_contended;
pub(crate) use rooted::RootedDirectory;
#[cfg(unix)]
pub(crate) use rooted::{CreatedContainmentFifo, CreatedFifoPin};

#[cfg(test)]
pub(crate) use lease::before_lock_test_hook;
#[cfg(test)]
#[path = "locks/tests/fixed_control.rs"]
mod fixed_control_tests;
#[cfg(test)]
#[path = "locks/tests/rooted_directory.rs"]
mod rooted_directory_tests;

// A Send or Sync implementation would make the corresponding inference ambiguous.
#[cfg(test)]
macro_rules! assert_thread_bound {
    ($ty:ty) => {{
        trait AmbiguousIfSend<A> {
            fn check() {}
        }
        impl<T: ?Sized> AmbiguousIfSend<()> for T {}
        impl<T: ?Sized + Send> AmbiguousIfSend<u8> for T {}
        let _ = <$ty as AmbiguousIfSend<_>>::check;

        trait AmbiguousIfSync<A> {
            fn check() {}
        }
        impl<T: ?Sized> AmbiguousIfSync<()> for T {}
        impl<T: ?Sized + Sync> AmbiguousIfSync<u8> for T {}
        let _ = <$ty as AmbiguousIfSync<_>>::check;
    }};
}
#[cfg(test)]
pub(crate) use assert_thread_bound;
