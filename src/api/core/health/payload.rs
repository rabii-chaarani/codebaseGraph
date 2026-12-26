use super::report::Measurements;
use super::*;
use serde_json::Value;
impl Measurements {
    pub(super) fn payload(
        self,
        runtime: &RepoRuntime,
        refresh: Value,
        status: Option<&Value>,
    ) -> Value {
        let mut payload = self.graph(runtime);
        payload["refresh"] = json!(status);
        payload["freshness"] = refresh["freshness"].clone();
        payload["refresh_readiness"] = refresh["readiness"].clone();
        payload["refresh_health"] = refresh;
        payload["maintenance"] =
            maintenance_health_payload(&crate::protocol::MaintenanceSummary::default());
        payload
    }
    fn graph(self, runtime: &RepoRuntime) -> Value {
        json!({
                "ok": self.total.is_ok(),
                "repo_root": runtime.repo_root,
                "database_path": runtime.db_path,
                "manifest_path": runtime.manifest_path,
                "storage_root": runtime.storage_root,
                "database_exists": self.database_exists,
                "manifest_exists": self.manifest_exists,
                "graph_readable": self.total.is_ok(),
                "total_nodes": self.total.as_ref().copied().unwrap_or_default(),
                "storage_format": runtime.storage_format(),
                "writable": runtime.writable,
                "active_generation": runtime.active_generation,
                "active_generation_published_at_unix_ms": published(runtime),
                "pending_runs": runtime.pending_runs,
                "cleanup_pending": runtime.cleanup_pending,
                "physical_database_bytes": self.physical_database_bytes,
                "logical_database_bytes": self.logical_database_bytes,
                "remediation": runtime.remediation(),
                "error": self.total.err(),
        })
    }
}
fn published(runtime: &RepoRuntime) -> Option<u64> {
    runtime
        .active_read
        .as_ref()
        .and_then(|snapshot| (snapshot.published_at_ms > 0).then_some(snapshot.published_at_ms))
}
