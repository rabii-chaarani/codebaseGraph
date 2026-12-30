extern crate alloc;

#[cfg(not(test))]
#[global_allocator]
static GLOBAL_ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(test)]
#[global_allocator]
static GLOBAL_ALLOCATOR:
    crate::storage::maintenance::collection::scheduler::allocation_boundary_test::Allocator =
    crate::storage::maintenance::collection::scheduler::allocation_boundary_test::Allocator;

pub mod adapters;
pub mod agent_hooks;
pub mod api;
// This private copy retains the upstream crate's unused public API and
// constant cfg branches so its source delta stays limited to the decoder fix.
#[allow(dead_code, unused_imports)]
#[rustfmt::skip]
#[path = "../vendor/zstd-native-0.1.2/src/mod.rs"]
mod zstd_native;
mod artifact_store;
mod bootstrap;
mod client_config;
mod client_process;
mod coordinator;
pub mod db_writer;
pub mod error;
mod execution;
mod file_names;
mod hash;
mod materialization_worker;
mod normalize;
mod parser;
mod partition_builder;
mod process_lifecycle;
mod profiles;
pub mod protocol;
mod scan;
mod search_index;
mod source_selection;
mod staging_writer;
mod storage;
mod syntax_materializer;
#[cfg(test)]
mod test_config;
#[cfg(test)]
mod test_paths;
mod tree_codec;

pub use error::MaterializationError;
pub use execution::{execute_materialization_pipeline, plan_materialization};
pub use protocol::{MaterializationInput, MaterializationResult};

pub use adapters::cli;
pub use bootstrap::run_from_env;
