use std::path::Path;

use crate::error::NativeError;
use crate::storage::locks::FileIdentity;

mod authority;
mod creation;
mod producer;

pub(crate) use authority::RootCreationAuthority;
pub(crate) use creation::FreshPublicationRoot;

/// Storage-private sealed-by-visibility producer interface. Implementations
/// borrow actual live owner/activity guards; serialized facts cannot implement
/// this at any external producer API boundary.
pub(in crate::storage) trait PublicationRootAuthority {
    fn root(&self) -> &Path;
    fn root_identity(&self) -> FileIdentity;
    fn coordination_identity(&self) -> FileIdentity;
    fn incarnation(&self) -> [u8; 32];
    #[cfg(test)]
    fn cohort_identity(&self) -> FileIdentity;
    fn revalidate(&self) -> Result<bool, NativeError>;
}
