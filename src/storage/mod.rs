pub(crate) mod atomic;
pub(crate) mod containment;
pub(crate) mod direct;
pub(crate) mod inventory;
pub(crate) mod layout;
pub(crate) mod locks;
pub(crate) mod maintenance;
pub(crate) mod managed;
pub(crate) mod run_workspace;

#[cfg(all(test, debug_assertions))]
#[path = "../../tests/support/storage_maintenance/collector.rs"]
mod maintenance_collector_tests;
pub(crate) mod syntax;

#[cfg(test)]
pub(crate) use maintenance::lifecycle::generations::tests::publish_fixture;
#[cfg(test)]
use maintenance::lifecycle::generations::tests::seal_fixture;
