use crate::api::catalog::schema_statements_from_copy_statements;
use crate::db_writer::{
    write_database_with_metrics, write_generated_database, LadybugWriteMetrics, LadybugWriteRequest,
};
use crate::error::NativeError;
use crate::protocol::NativeSyntaxMaterializationRequest;

pub(crate) fn write_graph_rows(
    request: &NativeSyntaxMaterializationRequest,
    copy_statements: &[String],
    has_external_search_backend: bool,
) -> Result<LadybugWriteMetrics, NativeError> {
    let use_ladybug_fts = request.include_fts && !has_external_search_backend;
    let generated = request.schema_statements.is_empty();
    let schema_statements = if generated {
        schema_statements_from_copy_statements(use_ladybug_fts, copy_statements)
    } else {
        request.schema_statements.clone()
    };
    // Ladybug COPY uses additional native working memory per execution thread.
    // Materialization parallelism is bounded separately; keep the database phase
    // single-threaded so the configured buffer pool remains the dominant allocation.
    let max_num_threads = 1;
    let input = LadybugWriteRequest {
        db_path: request.db_path.clone(),
        max_num_threads,
        defer_hash_indexes: true,
        include_fts: use_ladybug_fts,
        schema_statements,
        copy_statements: copy_statements.to_vec(),
    };
    if generated {
        write_generated_database(input)
    } else {
        write_database_with_metrics(input)
    }
}
