mod execution;
mod idle;
pub(crate) use idle::idle_refresh;
mod manifest;
mod migration;
pub(crate) use migration::destination::check_receipt;
pub(crate) use migration::syntax_plan;
mod options;
mod publication;
mod report;
mod request;
mod storage;
mod validation;

pub(crate) use execution::{
    execute_candidate_materialization, execute_materialization, execute_materialization_request,
};
pub(crate) use manifest::read_manifest;
pub(crate) use options::{MaterializationIntent, MaterializeOptions};
pub(crate) use publication::NativeVerifiedGeneration;
pub(crate) use report::plan_materialization_payload;
pub(crate) use request::{
    build_request, default_excluded_parts, read_codebase_graph_ignore,
    read_materialization_config_rules, read_request,
};

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(super) use tests::empty_test_response;
