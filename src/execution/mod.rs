mod parallel;
mod plan;
mod run;
mod timing;

pub use plan::plan_materialization;
pub(crate) use plan::refresh_plan;
pub(crate) use run::execute_for_publication;
pub use run::execute_materialization_pipeline;

#[cfg(test)]
#[path = "tests/fixtures.rs"]
mod fixtures;

#[cfg(test)]
mod refresh_tests;
