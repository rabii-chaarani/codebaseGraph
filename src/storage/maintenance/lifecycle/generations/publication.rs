mod locked;
mod locks;
mod origin;
mod predecessor;
mod scope;
mod seal;
mod successor;

use crate::storage::{layout::managed::ManagedLayout, managed::ManagedWriteSession};
pub(in crate::storage) use seal::seal_fixture;
struct FixturePublication<'a> {
    layout: &'a ManagedLayout,
    session: &'a ManagedWriteSession,
    generation: &'a str,
}
