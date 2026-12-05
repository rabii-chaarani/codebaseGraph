//! Durable cleanup of published, superseded generations.
//! The role reacquires the current writer, reader, and native-family exclusions before mutating storage.

mod control;
mod errors;
mod memory;
mod mutation;
mod plan;
mod proof;
mod state;
mod work;

pub(crate) use control::format::is_generation_payload;
pub(crate) use plan::prepare_work;
pub(crate) use state::{finish_work, GenerationPreparationState};
pub(crate) use work::GenerationWork;

#[cfg(test)]
#[path = "maintenance_generation_engine/tests/fault.rs"]
mod fault;

#[cfg(test)]
mod tests;
