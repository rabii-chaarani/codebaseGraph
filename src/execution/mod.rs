mod parallel;
mod plan;
mod run;
mod timing;

pub use plan::plan_materialization;
pub use run::execute_materialization_pipeline;

#[cfg(test)]
#[path = "tests/fixtures.rs"]
mod fixtures;
pub(crate) mod syntax;
