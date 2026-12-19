use serde::{Deserialize, Deserializer, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct QueryExecution {
    pub max_concurrent_reads: usize,
    pub max_queued_requests: usize,
    pub max_queued_bytes: usize,
    pub queue_timeout_ms: u64,
    pub threads_per_read: u64,
}

impl Default for QueryExecution {
    fn default() -> Self {
        Self {
            max_concurrent_reads: 4,
            max_queued_requests: 16,
            max_queued_bytes: 32 << 20,
            queue_timeout_ms: 5000,
            threads_per_read: 1,
        }
    }
}

pub(super) fn decode<'de, D: Deserializer<'de>>(d: D) -> Result<Option<QueryExecution>, D::Error> {
    let v = QueryExecution::deserialize(d)?;
    if !(1..=8).contains(&v.max_concurrent_reads)
        || v.max_queued_requests > 20
        || !(1..=64 << 20).contains(&v.max_queued_bytes)
        || !(1..=30000).contains(&v.queue_timeout_ms)
        || !(1..=4).contains(&v.threads_per_read)
    {
        return Err(serde::de::Error::custom("invalid query_execution limits"));
    }
    Ok(Some(v))
}
