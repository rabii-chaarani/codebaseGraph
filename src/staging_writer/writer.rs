use crate::api::catalog::schema_statements_from_copy_statements;
use crate::db_writer::{
    write_database_with_metrics, write_with_copy_observer, LadybugWriteMetrics, LadybugWriteRequest,
};
use crate::error::NativeError;
use crate::protocol::NativeSyntaxMaterializationRequest;

pub(crate) fn write_graph_rows(
    request: &NativeSyntaxMaterializationRequest,
    staging: &super::StagingResult,
    has_external_search_backend: bool,
) -> Result<LadybugWriteMetrics, NativeError> {
    let copy_statements = &staging.copy_statements;
    let use_ladybug_fts = request.include_fts && !has_external_search_backend;
    let schema_statements = if request.schema_statements.is_empty() {
        schema_statements_from_copy_statements(use_ladybug_fts, copy_statements)
    } else {
        request.schema_statements.clone()
    };
    // Ladybug COPY uses additional native working memory per execution thread.
    // Materialization parallelism is bounded separately; keep the database phase
    // single-threaded so the configured buffer pool remains the dominant allocation.
    let max_num_threads = 1;
    let write = LadybugWriteRequest {
        db_path: request.db_path.clone(),
        max_num_threads,
        defer_hash_indexes: true,
        include_fts: use_ladybug_fts,
        schema_statements,
        copy_statements: copy_statements.to_vec(),
    };
    match staging.after_copy(request.schema_statements.is_empty()) {
        Some(consumed) => write_with_copy_observer(write, consumed),
        None => write_database_with_metrics(write),
    }
}
