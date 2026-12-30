//! Read-only compatibility corpus from 7ec50e9's full, single-threaded
//! no-FTS build of the two Rust files in legacy/association/tests. The
//! compressed tuples contain only historical data, never executable code.
//! The fixture binds the four root-dependent identifiers to each temporary
//! repository. A fixed-width pathname keeps every native column offset intact.
use super::wire::Partition;
use crate::hash::partition_id;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
struct Corpus {
    root: String,
    caches: Vec<String>,
    manifest: String,
    staging: BTreeMap<String, String>,
}

#[derive(Deserialize, Serialize)]
struct Envelope {
    format_version: u64,
    artifact_key: String,
    partition_payload_sha256: String,
    partition: Partition,
}

pub(crate) fn repository() -> PathBuf {
    let parent = std::env::temp_dir().canonicalize().unwrap();
    let mut random = [0; 12];
    getrandom::fill(&mut random).unwrap();
    let name = crate::hash::hex_lower(&random);
    let room = 136 - parent.join("x/repository").to_str().unwrap().len() + 1;
    let path = parent.join(format!("{name:x<room$}")).join("repository");
    fs::create_dir_all(&path).unwrap();
    path
}

fn load() -> Corpus {
    let raw = crate::zstd_native::decompress(include_bytes!("historical/wire.zst")).unwrap();
    serde_json::from_slice(&raw).unwrap()
}

fn substitutions(old: &str, path: &Path) -> Vec<(String, String)> {
    let path = path.to_str().unwrap();
    let old_id = partition_id(old);
    let new_id = partition_id(path);
    let mut edits = Vec::new();
    for template in [
        "Contains|Repository:7d98ad90ac8076d2bda2|SourceRoot:$|repository_source_root",
        "Contains|SourceRoot:$|File:49bbc9cbbb161740f057|source_root_file",
        "Contains|SourceRoot:$|File:c46b6f3386ba91fc8fcb|source_root_file",
    ] {
        edits.push((
            partition_id(&template.replace('$', &old_id)),
            partition_id(&template.replace('$', &new_id)),
        ));
    }
    edits.push((old_id, new_id));
    edits.push((old.to_owned(), path.to_owned()));
    edits
}

fn rebind(mut text: String, edits: &[(String, String)]) -> String {
    for (old, new) in edits {
        let escaped = serde_json::to_string(new).unwrap();
        text = text.replace(old, &escaped[1..escaped.len() - 1]);
    }
    text
}

pub(crate) fn install(root: &Path, cache: &Path, db: &Path, manifest: &Path) {
    let corpus = load();
    let edits = substitutions(&corpus.root, root);
    write_catalog(db, &edits);
    fs::write(manifest, corpus.manifest).unwrap();
    for wire in corpus.caches {
        let mut envelope: Envelope = serde_json::from_str(&rebind(wire, &edits)).unwrap();
        envelope.partition.entry.edge_ids.sort();
        envelope.partition.edges.sort_by(|a, b| a.id.cmp(&b.id));
        envelope.partition_payload_sha256 = format!(
            "{:x}",
            Sha256::digest(serde_json::to_vec(&envelope.partition).unwrap())
        );
        let key = &envelope.artifact_key;
        let directory = cache.join(&key[..2]).join(key);
        fs::create_dir_all(&directory).unwrap();
        fs::write(
            directory.join("partition.json"),
            serde_json::to_vec_pretty(&envelope).unwrap(),
        )
        .unwrap();
    }
}

pub(crate) fn staging(root: &Path, destination: &Path) {
    let corpus = load();
    let edits = substitutions(&corpus.root, root);
    fs::create_dir_all(destination).unwrap();
    for (name, wire) in corpus.staging {
        let mut wire = rebind(wire, &edits);
        // Binding the SourceRoot also changes the Contains identifiers.
        // Retain the exact historical field order while restoring row order.
        if name == "contains.json" {
            let mut rows = wire
                .strip_prefix("[{")
                .unwrap()
                .strip_suffix("}]\n")
                .unwrap()
                .split("},{")
                .collect::<Vec<_>>();
            rows.sort_unstable();
            wire = format!("[{{{}}}]\n", rows.join("},{"));
        } else if name.contains("_contains__") && name.ends_with(".csv") {
            let mut rows = wire.lines().collect::<Vec<_>>();
            rows[1..].sort_unstable();
            wire = rows.join("\r\n") + "\r\n";
        }
        fs::write(destination.join(name), wire).unwrap();
    }
}

pub(crate) fn cache_bytes() -> Vec<u8> {
    load().caches.remove(0).into_bytes()
}

fn write_catalog(db: &Path, edits: &[(String, String)]) {
    let mut bytes =
        crate::zstd_native::decompress(include_bytes!("historical/catalog43.zst")).unwrap();
    let (old_root, new_root) = edits.last().unwrap();
    rebind_metadata(&mut bytes, old_root, new_root);
    for (old, new) in edits {
        let mut rest = bytes.as_mut_slice();
        while let Some(pos) = rest
            .windows(old.len())
            .position(|window| window == old.as_bytes())
        {
            rest[pos..pos + old.len()].copy_from_slice(new.as_bytes());
            rest = &mut rest[pos + old.len()..];
        }
    }
    fs::write(db, bytes).unwrap();
}

// In catalog43, the four raw path columns are fixed-width, but page 174
// contains one JSON object. Escaping a separator grows only that dictionary.
fn rebind_metadata(bytes: &mut [u8], old: &str, new: &str) {
    const PAGE: u32 = 174;
    const SIZE: usize = 4096;
    let object = |root: &str| serde_json::json!({"canonical_key":root}).to_string();
    let before = object(old);
    let after = object(new);
    if before.len() == after.len() {
        return;
    }
    let start = PAGE as usize * SIZE;
    let data = &mut bytes[start..start + SIZE];
    assert_eq!(&data[..before.len()], before.as_bytes());
    assert!(data[before.len()..].iter().all(|b| *b == 0));
    data[..after.len()].copy_from_slice(after.as_bytes());

    // All seven snapshots describe the same single-page byte column.
    let mut header = [0; 16];
    header[..4].copy_from_slice(&PAGE.to_le_bytes());
    header[4..8].copy_from_slice(&1u32.to_le_bytes());
    header[8..].copy_from_slice(&(before.len() as u64).to_le_bytes());
    let offsets: Vec<_> = bytes
        .windows(header.len())
        .enumerate()
        .filter_map(|(i, v)| (v == header).then_some(i))
        .collect();
    assert_eq!(offsets.len(), 7);
    for offset in offsets {
        bytes[offset + 8..offset + 16].copy_from_slice(&(after.len() as u64).to_le_bytes());
    }
}

#[test]
fn catalog_escapes_the_root_inside_json_only() {
    let old = load().root;
    let root = format!(
        r"\\?\D:\fixture\{:x<width$}",
        "",
        width = old.len() - r"\\?\D:\fixture\".len()
    );
    let db = crate::test_paths::unique_temp_dir("catalog-escape");
    write_catalog(&db, &substitutions(&old, Path::new(&root)));
    let catalog = fs::read(&db).unwrap();
    fs::remove_file(db).unwrap();
    let data = &catalog[174 * 4096..175 * 4096];
    let end = data.iter().position(|b| *b == 0).unwrap();
    let row: serde_json::Value = serde_json::from_slice(&data[..end]).unwrap();
    assert_eq!(row["canonical_key"], root);
    assert_eq!(&catalog[169 * 4096..][..root.len()], root.as_bytes());
}
