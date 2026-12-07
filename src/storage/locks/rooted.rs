mod anchor;
mod children;
#[cfg(unix)]
mod fifo;
mod name;
mod namespace;

#[cfg(unix)]
pub(crate) use self::fifo::{CreatedContainmentFifo, CreatedFifoPin};

use crate::storage::locks::FileIdentity;
use std::fs::File;

/// Actual directory anchor for fixed-name creation. Relative native operations
/// address this retained object even if a public ancestor/name is substituted.
/// Opening/preparing the anchor belongs outside a cleanup execution permit.
pub(crate) struct RootedDirectory {
    directory: File,
    identity: FileIdentity,
    _same_thread: std::marker::PhantomData<std::rc::Rc<()>>,
}
