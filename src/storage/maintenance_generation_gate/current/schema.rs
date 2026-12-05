use serde::Deserialize;

use crate::storage::maintenance_generation_gate::current::text::Text;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Current {
    pub(super) schema_version: u64,
    pub(super) generation_id: Text,
    pub(super) published_at: Text,
    pub(super) activated_at_ms: u64,
}
