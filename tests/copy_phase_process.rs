#![cfg(debug_assertions)]

use codebase_graph::api::SyntaxSnapshot;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[path = "support/cli_binary.rs"]
mod cli_binary;
use cli_binary::binary;

struct Fixture {
    root: PathBuf,
    direct: bool,
}

impl Fixture {
    fn new(direct: bool) -> Self {
        let root = std::env::temp_dir().join(format!(
            "copy-phase-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let root = fs::canonicalize(root).unwrap();
        fs::create_dir(root.join("src")).unwrap();
        if !direct {
            fs::create_dir(root.join(".codebaseGraph")).unwrap();
            fs::write(
                root.join(".codebaseGraph/config.json"),
                serde_json::to_vec(&json!({"schema_version":2,"repo_root":root})).unwrap(),
            )
            .unwrap();
        }
        Self { root, direct }
    }

    fn store(&self) -> PathBuf {
        self.root.join(".codebaseGraph/syntax-v6")
    }
    fn snapshot(&self) -> SyntaxSnapshot {
        SyntaxSnapshot::open(&self.store()).unwrap()
    }

    fn source(&self, label: &str) {
        fs::write(
            self.root.join("src/lib.rs"),
            format!("pub fn {label}() {{}}\n"),
        )
        .unwrap();
    }

    fn build(&self, spill_mib: u64) -> Command {
        let mut cmd = Command::new(binary());
        cmd.current_dir(&self.root)
            .args(["build", "--repo-root"])
            .arg(&self.root)
            .args([
                "--mode",
                "full",
                "--no-git",
                "--single-thread",
                "--spill-chunk-mib",
            ])
            .arg(spill_mib.to_string())
            .arg("--json");
        cmd
    }

    fn worker_record(&self) -> Value {
        let state = self.root.join(".codebaseGraph");
        let path = if self.direct {
            fs::read_dir(&state)
                .unwrap()
                .map(|e| e.unwrap().path())
                .find(|path| {
                    path.file_name()
                        .unwrap()
                        .to_string_lossy()
                        .starts_with(".direct-worker-")
                        && path.extension().is_some_and(|ext| ext == "json")
                })
                .unwrap()
        } else {
            state.join("storage/worker.json")
        };
        let state: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(state["version"], 2);
        let instance = Sha256::digest(state["nonce"].as_str().unwrap().as_bytes());
        json!({"pid":state["worker_pid"],"process_instance":format!("{instance:x}")})
    }

    fn observed_build(&self, label: &str, fail: bool) -> (Output, Value) {
        let barrier = self.root.join(label);
        let mut child = self
            .build(32)
            .env("CODEBASE_GRAPH_TEST_WORKER_START_BARRIER_DIR", &barrier)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(20);
        while !barrier.join("state-persisted.json").is_file() {
            if child.try_wait().unwrap().is_some() || Instant::now() >= deadline {
                let _ = child.kill();
                panic!(
                    "worker did not reach START: {:?}",
                    child.wait_with_output().unwrap()
                );
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let record = self.worker_record();
        let pid = record["pid"].as_u64().unwrap();
        // The worker creates a sibling with create_new only after syncing and
        // validating the complete candidate. Never replace the existing active.
        if fail {
            for sequence in 0..32 {
                fs::write(
                    self.store().join(format!(".active.tmp.{pid}.{sequence}")),
                    b"foreign",
                )
                .unwrap();
            }
        }
        fs::write(barrier.join("CONTINUE"), b"continue").unwrap();
        (child.wait_with_output().unwrap(), record)
    }

    fn read(&self, args: &[&str]) -> Value {
        let output = Command::new(binary())
            .current_dir(&self.root)
            .args(args)
            .args(["--json", "--repo-root"])
            .arg(&self.root)
            .output()
            .unwrap();
        assert_success(&output);
        serde_json::from_slice(&output.stdout).unwrap()
    }
    fn search(&self, label: &str) -> Vec<String> {
        self.read(&["codebase-search", "--label", label])["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["preview"].as_str().unwrap().to_owned())
            .collect()
    }
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "CLI failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn process_instance(event: &Value) -> Result<&str, &'static str> {
    if !event["pid"]
        .as_u64()
        .is_some_and(|pid| pid > 0 && pid <= u32::MAX as u64)
    {
        return Err("phase trace has no valid diagnostic PID");
    }
    let instance = event["process_instance"]
        .as_str()
        .ok_or("phase trace has no process instance")?;
    if instance.len() != 64
        || !instance
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err("phase trace has an invalid process instance");
    }
    Ok(instance)
}

fn distinct_phase_processes(events: &[&Value]) -> Result<(), &'static str> {
    if events.len() < 2 {
        return Err("process isolation needs multiple phase records");
    }
    let mut instances = BTreeSet::new();
    for event in events {
        if !instances.insert(process_instance(event)?) {
            return Err("multiple phases executed in one process instance");
        }
    }
    Ok(())
}

#[test]
fn phase_process_oracle_accepts_reused_pid_but_rejects_reused_process() {
    let first = json!({"pid": 42, "process_instance": "a".repeat(64)});
    let next = json!({"pid": 42, "process_instance": "b".repeat(64)});
    assert!(distinct_phase_processes(&[&first, &next]).is_ok());
    assert!(distinct_phase_processes(&[&first, &first]).is_err());
    let changed_pid = json!({"pid": 43, "process_instance": "a".repeat(64)});
    assert!(distinct_phase_processes(&[&first, &changed_pid]).is_err());
}

#[test]
fn phase_process_oracle_rejects_missing_or_invalid_evidence() {
    let valid = json!({"pid": 42, "process_instance": "a".repeat(64)});
    assert!(distinct_phase_processes(&[]).is_err());
    assert!(distinct_phase_processes(&[&valid]).is_err());
    for invalid in [
        json!({"pid": 43}),
        json!({"process_instance": "b".repeat(64)}),
        json!({"pid": 0, "process_instance": "b".repeat(64)}),
        json!({"pid": "43", "process_instance": "b".repeat(64)}),
        json!({"pid": 43, "process_instance": ""}),
        json!({"pid": 43, "process_instance": "B".repeat(64)}),
        json!({"pid": 43, "process_instance": "g".repeat(64)}),
    ] {
        assert!(distinct_phase_processes(&[&valid, &invalid]).is_err());
    }
}

fn bundle_hashes(store: &Path) -> BTreeMap<PathBuf, String> {
    fs::read_dir(store)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name == "active" || name.starts_with("generation-") || name.starts_with("tree-")
        })
        .map(|path| {
            let hash = format!("{:x}", Sha256::digest(fs::read(&path).unwrap()));
            (path, hash)
        })
        .collect()
}

#[test]
fn syntax_publication_failure_preserves_managed_and_direct_bundles() {
    for direct in [false, true] {
        let fixture = Fixture::new(direct);
        fixture.source("stable_marker");
        let (initial, first) = fixture.observed_build("initial", false);
        assert_success(&initial);
        let before = bundle_hashes(&fixture.store());
        assert_eq!(before.len(), 3);
        assert_eq!(fixture.search("stable_marker"), ["stable_marker"]);
        fixture.source("failed_marker");
        let (failed, second) = fixture.observed_build("failed", true);
        assert!(!failed.status.success());
        let diagnostic = String::from_utf8_lossy(&failed.stderr);
        let expected = std::io::Error::from_raw_os_error(if cfg!(windows) { 80 } else { 17 });
        assert!(
            diagnostic.contains(&expected.to_string()) || diagnostic.contains("os error 183"),
            "{diagnostic}"
        );
        let after = bundle_hashes(&fixture.store());
        assert_eq!(
            after.len(),
            before.len() + 2,
            "the full candidate was not staged"
        );
        for (path, digest) in before {
            assert_eq!(after[&path], digest);
        }
        assert_eq!(fixture.search("stable_marker"), ["stable_marker"]);
        assert!(fixture.search("failed_marker").is_empty());
        fixture.source("recovered_marker");
        let (recovered, third) = fixture.observed_build("recovery", false);
        assert_success(&recovered);
        assert_eq!(distinct_phase_processes(&[&first, &second, &third]), Ok(()));
        assert_eq!(fixture.search("recovered_marker"), ["recovered_marker"]);
        assert!(fixture.search("failed_marker").is_empty());
        assert!(!fixture.store().join("publication").exists());
        fs::remove_dir_all(fixture.root).unwrap();
    }
}

#[test]
fn jumbo_span_survives_real_publication_and_fresh_process_read() {
    let fixture = Fixture::new(true);
    let padding = "x".repeat(2 * 1024 * 1024);
    let identifier = "long_name".repeat(32);
    let body =
        format!("/*{padding}*/\npub fn jumbo_record_marker() {{}}\nfn {identifier}() {{}}\n");
    fs::write(fixture.root.join("src/lib.rs"), &body).unwrap();
    assert_success(&fixture.build(1).output().unwrap());
    let tree = fixture.snapshot().tree("src/lib.rs").unwrap();
    let comment = tree
        .tree
        .nodes
        .iter()
        .find(|n| n.kind == "block_comment")
        .unwrap();
    assert_eq!(tree.source_len, body.len());
    assert_eq!(comment.bytes, 0..padding.len() + 4);
    // Anonymous delimiters make this a non-leaf in the Rust grammar.
    assert_eq!(comment.preview, None);
    let queried = fixture.read(&[
        "graph-query",
        "--language",
        "rust",
        "--query",
        "(block_comment) @comment",
    ]);
    assert_eq!(queried["complete"], true);
    let capture = &queried["matches"][0]["captures"][0];
    assert_eq!(capture["id"]["path"], "src/lib.rs");
    let range: std::ops::Range<usize> = serde_json::from_value(capture["bytes"].clone()).unwrap();
    assert_eq!(range, comment.bytes);
    assert_eq!(&body[range], format!("/*{padding}*/"));
    assert_eq!(fixture.search(&identifier[..160]), [&identifier[..160]]);
    assert_eq!(
        fixture.search("jumbo_record_marker"),
        ["jumbo_record_marker"]
    );
    fs::remove_dir_all(fixture.root).unwrap();
}

#[test]
fn large_tree_reopens_with_stable_identities_edges_and_search() {
    let fixture = Fixture::new(true);
    let mut body = String::new();
    let expected = (0..1400)
        .map(|index| {
            let name = format!("chunk_symbol_{index:04}");
            body.push_str(&format!("pub fn {name}() -> usize {{ {index} }}\n"));
            name
        })
        .collect::<Vec<_>>();
    fs::write(fixture.root.join("src/lib.rs"), &body).unwrap();
    let built = fixture.build(1).output().unwrap();
    assert_success(&built);
    let response: Value = serde_json::from_slice(&built.stdout).unwrap();
    assert_eq!(response["artifacts_rebuilt"], 1);
    let snapshot = fixture.snapshot();
    let tree = snapshot.tree("src/lib.rs").unwrap().tree;
    assert_eq!(tree.nodes[0].kind, "source_file");
    assert_eq!(tree.nodes[0].subtree_end, tree.nodes.len());
    let mut functions = BTreeMap::new();
    for (ordinal, node) in tree.nodes.iter().enumerate() {
        if let Some(parent) = node.parent {
            assert!(parent < ordinal && tree.nodes[parent].subtree_end >= node.subtree_end);
        } else {
            assert_eq!(ordinal, 0);
        }
        if node.kind == "identifier" && node.field == Some("name") {
            let parent = node.parent.unwrap();
            assert_eq!(tree.nodes[parent].kind, "function_item");
            assert_eq!(tree.nodes[parent].parent, Some(0));
            let label = node.preview.as_ref().unwrap();
            assert_eq!(label, &body[node.bytes.clone()]);
            assert!(functions.insert(label.clone(), parent).is_none());
        }
    }
    assert_eq!(functions.keys().cloned().collect::<Vec<_>>(), expected);
    let query = fixture.read(&[
        "graph-query",
        "--language",
        "rust",
        "--query",
        "(source_file (function_item)+ @item)",
    ]);
    assert_eq!(query["complete"], true);
    let captures = query["matches"][0]["captures"].as_array().unwrap();
    assert_eq!(captures.len(), 1400);
    let mut ids = BTreeSet::new();
    for (capture, ordinal) in captures.iter().zip(functions.values()) {
        assert_eq!(capture["id"]["path"], "src/lib.rs");
        assert_eq!(capture["id"]["ordinal"], *ordinal);
        assert_eq!(capture["kind"], "function_item");
        assert!(ids.insert(capture["id"].to_string()));
    }
    let control = Fixture::new(true);
    fs::write(control.root.join("src/lib.rs"), &body).unwrap();
    assert_success(&control.build(32).output().unwrap());
    assert_eq!(control.snapshot().generation(), snapshot.generation());
    assert_eq!(control.snapshot().tree("src/lib.rs").unwrap().tree, tree);
    for label in ["chunk_symbol_0000", "chunk_symbol_1399"] {
        assert_eq!(fixture.search(label), [label]);
        assert_eq!(control.search(label), fixture.search(label));
    }
    drop(snapshot);
    fs::remove_dir_all(fixture.root).unwrap();
    fs::remove_dir_all(control.root).unwrap();
}
