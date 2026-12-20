#[path = "presentation_support/schema.rs"]
mod schema;
pub(crate) use schema::*;
#[path = "presentation_support/helpers.rs"]
mod helpers;
pub(crate) use helpers::*;
#[path = "presentation_support/syntax.rs"]
mod syntax;
pub(crate) use syntax::*;

#[path = "presentation_support/health.rs"]
mod health;
pub(crate) use health::*;
#[path = "presentation_support/maintenance.rs"]
mod maintenance;
use maintenance::*;
#[path = "presentation_support/buckets.rs"]
mod buckets;
use buckets::*;
#[path = "presentation_support/refresh.rs"]
mod refresh;
use refresh::*;
#[path = "presentation_support/scalars.rs"]
mod scalars;
use scalars::*;

#[path = "presentation_support/paths.rs"]
mod paths;
use paths::*;
#[path = "presentation_support/search.rs"]
mod search;
pub(crate) use search::*;
#[path = "presentation_support/query.rs"]
mod query;
pub(crate) use query::*;
#[path = "presentation_support/context.rs"]
mod context;
pub(crate) use context::*;

#[path = "presentation_support/plan.rs"]
mod plan;
pub(crate) use plan::*;
#[path = "presentation_support/uninstall.rs"]
mod uninstall;
pub(crate) use uninstall::*;
#[path = "presentation_support/spec.rs"]
mod spec;
use spec::*;
#[path = "presentation_support/columns.rs"]
mod columns;
use columns::*;
#[path = "presentation_support/labels.rs"]
mod labels;
use labels::*;
#[path = "presentation_support/expressions.rs"]
mod expressions;
use expressions::*;
#[path = "presentation_support/values.rs"]
mod values;
use values::*;
#[path = "presentation_support/formatting.rs"]
mod formatting;
use formatting::block_json_value;
pub(crate) use formatting::block_value;

#[cfg(test)]
#[test]
fn syntax_block_lists_fields() {
    let node = serde_json::json!({"type":"method","fields":{"body":{}}});
    assert_eq!(syntax::describe(&node), "node method fields=body");
}

#[cfg(test)]
#[test]
fn health_counts_default_only_for_invalid_values() {
    let data = serde_json::json!({"a":42,"b":-1});
    assert_eq!(health::count(&data, "a"), 42);
    assert_eq!(health::count(&data, "b"), 0);
}

#[cfg(test)]
#[test]
fn query_row_uses_names_only_when_lengths_match() {
    let row = serde_json::json!([2]);
    assert_eq!(query::row_text(&["n".into()], &row), "n=2");
    assert_eq!(query::row_text(&[], &row), "2");
}

#[cfg(test)]
#[test]
fn nested_expressions_preserve_inner_commas() {
    assert_eq!(
        expressions::split_return_expressions("f(a, b), c"),
        ["f(a, b)", "c"]
    );
}
