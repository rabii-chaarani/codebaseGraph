use super::{
    images::object_image,
    ledger::Ledger,
    names::{destination, NAMES},
    COUNT, LEDGER,
};
use crate::storage::layout::managed::ManagedLayout;
use crate::storage::locks::{self, path_identity, FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::ledger::identity::LedgerBinding;
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use sha2::{Digest, Sha256};
use std::path::PathBuf;

use std::io::{Seek, SeekFrom, Write};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn staged_generation_gate_authenticates_each_restart_prefix_until_activation() {
    let mut operation = [0; 32];
    getrandom::fill(&mut operation).unwrap();
    let suffix = operation
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    let fixture = Fixture(std::env::temp_dir().join(format!("cgraph-gate-stage-{suffix}")));
    let layout = ManagedLayout::new(&fixture.0);
    // Build an old, unenrolled namespace. ensure_roots() is a producer
    // factory and would already create the fresh artifact coordination.
    for path in [
        layout.storage_root().to_path_buf(),
        layout.generations_root(),
        layout.runs_root(),
        layout.artifacts_root(),
    ] {
        std::fs::create_dir_all(path).unwrap();
    }
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(layout.writer_lock_path())
        .unwrap();
    let managed = RootedDirectory::open(&fixture.0, path_identity(&fixture.0).unwrap()).unwrap();
    let root = managed.open_directory(b"artifacts").unwrap();
    let nonce = [42; 32];
    let mut use_file = root.create_new(b".use.lock").unwrap();
    use_file
        .write_all(&locks::encode_coordination_incarnation(nonce))
        .unwrap();
    let domain = ReferenceDomain::managed(&layout).unwrap();
    let mut ledger = Ledger {
        binding: LedgerBinding {
            managed: managed.identity(),
            artifact: root.identity(),
            writer: domain.scope.writer,
            coordination: locks::file_identity(&use_file).unwrap(),
            nonce,
            scope: Sha256::digest(serde_json::to_vec(&domain.scope).unwrap()).into(),
        },
        operation,
        index: 0,
        ids: [FileIdentity::from_fixed_words(0, 0); COUNT],
    };
    let mut ledger_file = root.create_new(LEDGER).unwrap();
    locks::set_created_file_nonce(&ledger_file, &operation).unwrap();
    let persist = |file: &mut std::fs::File, ledger: Ledger| {
        file.seek(SeekFrom::Start(0)).unwrap();
        file.write_all(&ledger.encode()).unwrap();
        file.sync_all().unwrap();
    };
    let mut bytes = [0; 4096];
    for (i, control_name) in NAMES.iter().enumerate().take(16) {
        let parent = if destination(i) { &managed } else { &root };
        let mut file = parent.create_new(control_name).unwrap();
        locks::set_created_file_nonce(&file, &operation).unwrap();
        let own = locks::file_identity(&file).unwrap();
        let len = object_image(&domain, ledger, own, i, &mut bytes).unwrap();
        if i >= 11 {
            persist(&mut ledger_file, ledger);
            assert!(
                domain.staged_generation_gate(&managed).unwrap(),
                "empty {i}"
            );
            let split = len / 2;
            file.write_all(&bytes[..split]).unwrap();
            assert!(
                domain.staged_generation_gate(&managed).unwrap(),
                "prefix {i}"
            );
            file.seek(SeekFrom::Start(0)).unwrap();
            file.write_all(b"!").unwrap();
            assert!(
                domain.staged_generation_gate(&managed).is_err(),
                "corrupt {i}"
            );
            file.seek(SeekFrom::Start(0)).unwrap();
        }
        file.write_all(&bytes[..len]).unwrap();
        if i >= 11 {
            assert_eq!(
                domain.staged_generation_gate(&managed).unwrap(),
                i != 15,
                "full image {i}"
            );
        }
        ledger.ids[i] = own;
        ledger.index += 1;
        persist(&mut ledger_file, ledger);
    }
    assert!(!domain.staged_generation_gate(&managed).unwrap());
}
