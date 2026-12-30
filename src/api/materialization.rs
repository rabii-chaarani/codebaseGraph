mod execution;
mod migration;
pub(crate) use migration::destination::check_receipt;
pub(crate) use migration::{complete_supervised, observe_before_dispatch, syntax_plan};
mod options;
mod report;
mod request;

pub(crate) use execution::{execute_candidate_materialization, execute_materialization};
pub(crate) use options::{MaterializationIntent, MaterializeOptions};
pub(crate) use report::plan_materialization_payload;
pub(crate) use request::{
    build_request, default_excluded_parts, read_codebase_graph_ignore,
    read_materialization_config_rules,
};

#[cfg(test)]
mod tests;
#[cfg(test)]
use execution::execute_materialization_request;
#[cfg(test)]
pub(super) use tests::empty_test_response;
