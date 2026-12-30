use crate::protocol::NativeSyntaxMaterializationResponse;
use std::path::Path;
mod plan;
pub(crate) use plan::plan_materialization_payload;
#[cfg(test)]
mod tests;
