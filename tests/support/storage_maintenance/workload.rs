//! DC-S5 workload and independent public-response oracles.
//!
//! The schedule includes failure/maintenance boundaries that require real runtime
//! hooks. Merely constructing it is not evidence that those boundaries executed.
//! These helpers never create journals, ownership records, or retirement receipts.

use super::{observe_small_tree, FixtureRoot, ObservedEntry, ObservedKind};
use codebase_graph::api::{
    CodebaseGraphApi, MaterializationRequest, OperationInvocation, OperationRequest, OutputFormat,
    RepoSelector, RepositoryLifecycleRequest,
};
use codebase_graph::protocol::NativeSyntaxMaterializationResponse;
use serde_json::json;
use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    process::{Command, Stdio},
};

pub const UPDATES: usize = 20;
pub const STABLE_PATH: &str = "src/stable.rs";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureBoundary {
    ArtifactTemporaryWrite,
    ArtifactReplacement,
    Publication,
    Detachment,
    Deletion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkloadStep {
    WriteRevision {
        revision: usize,
    },
    Publish {
        revision: usize,
    },
    FailAt {
        revision: usize,
        boundary: FailureBoundary,
    },
    UnchangedRefresh {
        revision: usize,
    },
    MaintenanceWithoutEdit {
        revision: usize,
    },
}

pub fn qualification_schedule() -> Vec<WorkloadStep> {
    let boundaries = [
        FailureBoundary::ArtifactTemporaryWrite,
        FailureBoundary::ArtifactReplacement,
        FailureBoundary::Publication,
        FailureBoundary::Detachment,
        FailureBoundary::Deletion,
    ];
    let mut steps = Vec::new();
    for revision in 1..=UPDATES {
        steps.push(WorkloadStep::WriteRevision { revision });
        let boundary = (revision % 4 == 0).then(|| boundaries[revision / 4 - 1]);
        // Producer interruptions happen while new source is still unpublished.
        // Replacement additionally needs a real producer replacement fixture.
        if let Some(
            boundary @ (FailureBoundary::ArtifactTemporaryWrite
            | FailureBoundary::ArtifactReplacement
            | FailureBoundary::Publication),
        ) = boundary
        {
            steps.push(WorkloadStep::FailAt { revision, boundary });
        }
        steps.push(WorkloadStep::Publish { revision });
        // Retirement interruptions need an already published successor and the
        // real collector's owned, eligible predecessor; a filename is no proof.
        if let Some(boundary @ (FailureBoundary::Detachment | FailureBoundary::Deletion)) = boundary
        {
            steps.push(WorkloadStep::FailAt { revision, boundary });
        }
        steps.push(WorkloadStep::UnchangedRefresh { revision });
        steps.push(WorkloadStep::MaintenanceWithoutEdit { revision });
    }
    steps
}

pub struct WorkloadPair {
    pub churn: FixtureRoot,
    pub control: FixtureRoot,
    // Equal repository basenames and equally shaped parent paths keep public
    // repo_name/source-unit search documents controlled between both arms.
    _churn_workspace: FixtureRoot,
    _control_workspace: FixtureRoot,
}

impl WorkloadPair {
    pub fn new() -> std::io::Result<Self> {
        let churn_workspace = FixtureRoot::new("workload")?;
        let control_workspace = FixtureRoot::new("workload")?;
        fn repository(workspace: &FixtureRoot) -> std::io::Result<FixtureRoot> {
            let path = workspace.path().join("repository");
            fs::create_dir(&path)?;
            Ok(FixtureRoot { path })
        }
        let churn = repository(&churn_workspace)?;
        let control = repository(&control_workspace)?;
        let pair = Self {
            churn,
            control,
            _churn_workspace: churn_workspace,
            _control_workspace: control_workspace,
        };
        pair.churn.write_revision(0)?;
        pair.control.write_revision(UPDATES)?;
        Ok(pair)
    }

    /// Compare source bytes only: the control deliberately has a different
    /// creation history, independent storage, and independent timestamps.
    pub fn assert_equal_final_sources(&self) {
        for path in ["src/lib.rs", STABLE_PATH] {
            assert_eq!(
                fs::read(self.churn.path().join(path)).unwrap(),
                fs::read(self.control.path().join(path)).unwrap(),
                "final source differs at {path}"
            );
        }
    }
}

#[path = "operations.rs"]
mod operations;
#[path = "request.rs"]
mod request;
pub use operations::health;
#[cfg(debug_assertions)]
pub fn pending_snapshot(root: &FixtureRoot, revision: usize) -> Result<BehaviorSnapshot, String> {
    BehaviorSnapshot::observe_generation(root, revision, true)
}
pub use operations::{install, materialize, BehaviorSnapshot};

/// Exercise the public refresh-intent path. Explicit Materialize operations
/// deliberately assemble a candidate even for unchanged source and are not a
/// substitute for this CLI watch-once opportunity.
pub fn unchanged_refresh(root: &FixtureRoot) -> Result<String, String> {
    let before = health(root)?;
    let generation = before["generation"]
        .as_str()
        .ok_or("missing active generation before refresh")?;
    let binary = std::env::var_os("CARGO_BIN_EXE_codebase-graph")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_codebase-graph")));
    let output = Command::new(binary)
        .current_dir(root.path())
        .args([
            "watch",
            "--once",
            "--mode",
            "changed",
            "--no-git",
            "--single-thread",
            "--max-parallelism",
            "1",
            "--repo-root",
        ])
        .arg(root.path())
        .stdin(Stdio::null())
        .output()
        .map_err(|error| error.to_string())?;
    let stdout = String::from_utf8(output.stdout).map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "watch-once failed: status={} stdout={} stderr={}",
            output.status,
            stdout,
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let events = stdout
        .lines()
        .filter(|line| line.starts_with("watch "))
        .collect::<Vec<_>>();
    if events.len() != 1 {
        return Err(format!("expected one refresh event: {stdout}"));
    }
    let fields = events[0]
        .split_whitespace()
        .filter_map(|field| field.split_once('='))
        .collect::<BTreeMap<_, _>>();
    for (field, expected) in [
        ("event", "refreshed"),
        ("event_count", "0"),
        ("changed_paths", "0"),
        ("rebuilt", "0"),
        ("deleted", "0"),
        ("skipped", "true"),
        ("database_written", "false"),
    ] {
        if fields.get(field) != Some(&expected) {
            return Err(format!(
                "unchanged refresh has unexpected {field}: {stdout}"
            ));
        }
    }
    let after = health(root)?;
    if after["generation"].as_str() != Some(generation) {
        return Err("unchanged refresh published another generation".into());
    }
    Ok(events[0].into())
}

#[derive(Debug, PartialEq, Eq)]
pub struct StableArtifact {
    content_hash: String,
    artifact_key: String,
    observations: BTreeMap<PathBuf, ObservedEntry>,
}

impl StableArtifact {
    /// Follow the verified active inventory to the stable frame. Compare its
    /// actual bytes and metadata, independently of the reuse counter.
    pub fn observe(root: &FixtureRoot) -> Result<Self, String> {
        use codebase_graph::api::SyntaxSnapshot;
        use sha2::{Digest, Sha256};
        let health = health(root)?;
        let fixture = fs::canonicalize(root.path()).map_err(|e| e.to_string())?;
        let dir = fs::canonicalize(root.path().join(".codebaseGraph/syntax-v6"))
            .map_err(|e| e.to_string())?;
        if !dir.starts_with(&fixture) {
            return Err("syntax storage escaped fixture".into());
        }
        let snapshot = SyntaxSnapshot::open(&dir).map_err(|e| e.to_string())?;
        let hex = |hash: &[u8]| hash.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let generation = hex(&snapshot.generation());
        if health["graph_readable"] != true
            || health["generation"] != generation
            || snapshot.paths().collect::<Vec<_>>() != ["src/lib.rs", STABLE_PATH]
        {
            return Err(format!(
                "active syntax inventory changed or incomplete: {health}"
            ));
        }
        let active = fs::read(dir.join("active")).map_err(|e| e.to_string())?;
        if active.len() != 72 || active[4..36] != snapshot.generation() {
            return Err("active pointer changed".into());
        }
        let slot = u32::from_le_bytes(active[36..40].try_into().unwrap());
        let inventory = fs::read(dir.join(format!("generation-{generation}-{slot}")))
            .map_err(|e| e.to_string())?;
        if hex(&Sha256::digest(&inventory)) != generation {
            return Err("generation digest mismatch".into());
        }
        let index: serde_json::Value =
            serde_json::from_slice(&inventory).map_err(|e| e.to_string())?;
        let entry = &index["files"][1];
        let key = entry["key"].as_str().ok_or("missing stable syntax key")?;
        let source = fs::read(root.path().join(STABLE_PATH)).map_err(|e| e.to_string())?;
        let hash = Sha256::digest(source);
        if key.len() != 64
            || !key.bytes().all(|b| b.is_ascii_hexdigit())
            || entry["path"] != STABLE_PATH
            || entry["profile"]["language"] != "rust"
            || entry["source"] != json!(hash[..])
        {
            return Err("invalid stable source identity".into());
        }
        let frame = &index["frames"][key];
        let digest: [u8; 32] =
            serde_json::from_value(frame["digest"].clone()).map_err(|e| e.to_string())?;
        let file = dir.join(format!(
            "tree-{}-{}",
            hex(&digest),
            frame["slot"].as_u64().ok_or("missing frame slot")?
        ));
        snapshot.tree(STABLE_PATH).map_err(|e| e.to_string())?;
        let observations = observe_small_tree(&file).map_err(|e| e.to_string())?;
        if !observations.get(&PathBuf::new()).is_some_and(
            |e| matches!(&e.kind,ObservedKind::File(bytes) if Sha256::digest(bytes)[..]==digest),
        ) {
            return Err("missing, linked, or corrupt stable frame".into());
        }
        Ok(Self {
            content_hash: hex(&hash),
            artifact_key: key.into(),
            observations,
        })
    }

    pub fn assert_reused(&self, current: &Self, response: &NativeSyntaxMaterializationResponse) {
        assert!(
            !response.skipped
                && response.storage_format == "syntax-v6"
                && response.active_generation.is_some(),
            "source update must actually publish"
        );
        assert!(
            response.artifacts_reused >= 1,
            "producer did not report any reused artifact"
        );
        assert_eq!(
            self, current,
            "unchanged source cache bytes/identity/metadata changed"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::operations::{project_context, project_search};
    use super::*;

    #[test]
    fn schedule_covers_twenty_updates_and_each_required_interruption_boundary() {
        let schedule = qualification_schedule();
        let publications = schedule
            .iter()
            .filter_map(|step| match step {
                WorkloadStep::Publish { revision } => Some(*revision),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(publications, (1..=UPDATES).collect::<Vec<_>>());
        let failures = schedule
            .iter()
            .filter_map(|step| match step {
                WorkloadStep::FailAt { boundary, .. } => Some(*boundary),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(
            failures,
            vec![
                FailureBoundary::ArtifactTemporaryWrite,
                FailureBoundary::ArtifactReplacement,
                FailureBoundary::Publication,
                FailureBoundary::Detachment,
                FailureBoundary::Deletion,
            ]
        );
        for revision in 1..=UPDATES {
            let start = schedule
                .iter()
                .position(|step| *step == WorkloadStep::Publish { revision })
                .unwrap();
            let end = schedule
                .iter()
                .position(|step| *step == WorkloadStep::MaintenanceWithoutEdit { revision })
                .unwrap();
            let written = schedule
                .iter()
                .position(|step| *step == WorkloadStep::WriteRevision { revision })
                .unwrap();
            assert!(written < start);
            if let Some((failure, boundary)) =
                schedule
                    .iter()
                    .enumerate()
                    .find_map(|(index, step)| match step {
                        WorkloadStep::FailAt {
                            revision: found,
                            boundary,
                        } if *found == revision => Some((index, boundary)),
                        _ => None,
                    })
            {
                match boundary {
                    FailureBoundary::Detachment | FailureBoundary::Deletion => {
                        assert!(failure > start)
                    }
                    _ => assert!(written < failure && failure < start),
                }
            }

            assert!(schedule[start..end].contains(&WorkloadStep::UnchangedRefresh { revision }));
        }
    }

    #[test]
    fn independent_control_matches_twenty_source_updates_without_rewriting_stable_input() {
        let pair = WorkloadPair::new().unwrap();
        assert_eq!(
            pair.churn.path().file_name(),
            pair.control.path().file_name()
        );
        assert_ne!(pair.churn.path(), pair.control.path());
        let before = observe_small_tree(&pair.churn.path().join(STABLE_PATH)).unwrap();
        for revision in 1..=UPDATES {
            pair.churn.write_revision(revision).unwrap();
            assert_eq!(
                observe_small_tree(&pair.churn.path().join(STABLE_PATH)).unwrap(),
                before
            );
        }
        pair.assert_equal_final_sources();
        let source = fs::read_to_string(pair.churn.path().join("src/lib.rs")).unwrap();
        assert!(source.contains("revision_20()"));
        for revision in 0..UPDATES {
            assert!(!source.contains(&format!("revision_{revision}()")));
        }
    }

    fn hit() -> serde_json::Value {
        json!({"id":{"path":"src/lib.rs","tree_key":"stable-key","ordinal":4},"kind":"identifier","language":"rust","field":"name","bytes":{"start":2,"end":13},"lines":{"start":1,"end":1},"preview":"revision_20","child_count":0,"missing":false,"error":false,"has_error":false})
    }

    #[test]
    fn search_oracle_preserves_syntax_identity_rank_spans_and_content() {
        let original = hit();
        for (field, changed) in [
            (
                "id",
                json!({"path":"other.rs","tree_key":"other","ordinal":4}),
            ),
            ("bytes", json!({"start":4,"end":15})),
            ("lines", json!({"start":2,"end":2})),
            ("preview", json!("other")),
        ] {
            let mut other = original.clone();
            other[field] = changed;
            assert_ne!(
                project_search(&[original.clone(), other.clone()]).unwrap(),
                project_search(&[other, original.clone()]).unwrap()
            );
        }
    }

    #[test]
    fn oracle_rejects_missing_response_fields_and_preserves_context_multiplicity() {
        assert!(project_search(&[json!({"label":"revision_20"})]).is_err());
        let row = hit();
        let projected = project_context(&row).unwrap();
        let one = vec![projected.clone()];
        let duplicate = vec![projected.clone(), projected];
        assert_ne!(one, duplicate);
        let mut changed_relation = row.clone();
        changed_relation["field"] = json!("body");
        assert_ne!(
            project_context(&row).unwrap(),
            project_context(&changed_relation).unwrap()
        );
    }
}
