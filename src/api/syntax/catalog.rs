use super::*;
use crate::{parser::grammar_node_types, profiles::built_in_profiles, protocol::LanguageProfile};

mod grammar;
pub use grammar::syntax_fingerprint;
use grammar::{languages, profile};
pub(super) fn catalog(id: &str, args: &Value) -> Result<Value> {
    match id {
        "schema" => Ok(
            json!({"languages":languages(),"node_id":["path","tree_key","ordinal"],"lines":"one-based","bytes":"zero-based, exclusive end"}),
        ),
        "query-helpers" => Ok(
            json!({"language":"rust","query":"(function_item name: (identifier) @name)","max_query_bytes":4096}),
        ),
        _ => {
            let p = profile(string(args, "language")?)?;
            let nodes: Value =
                serde_json::from_str(grammar_node_types(&p).unwrap()).map_err(invalid)?;
            Ok(json!({"language":p.language,"nodes":nodes}))
        }
    }
}
mod fields;
mod operations;
pub(crate) use operations::descriptors;
#[cfg(test)]
mod tests;
