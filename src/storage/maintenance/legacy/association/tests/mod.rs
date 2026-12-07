use super::*;
use crate::protocol::{NativeManifest, NativeSyntaxMaterializationRequest};
use crate::storage::maintenance::inspection::native_projection as native;
use {
    crate::storage::layout::create_fresh_reference_root,
    crate::storage::layout::generation::managed_generation_id,
    crate::storage::layout::managed::ManagedLayout,
};
use {
    crate::storage::locks::open_locked, crate::storage::locks::path_identity,
    crate::storage::locks::LockMode,
};
use {
    crate::storage::maintenance::lifecycle::ownership::initialize_fresh_reference_domain,
    crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch,
    crate::storage::maintenance::lifecycle::ownership::EpochObservation,
    crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
};
#[derive(Default)]
struct Certificates(std::cell::RefCell<Vec<[u8; LEGACY_CERTIFICATE_BYTES]>>);
impl ReplayLegacyCertificates for Certificates {
    fn replay(
        &self,
        _: &CleanupMemory,
        emit: &mut dyn FnMut(LegacyCacheCertificate) -> Result<(), LegacyIssue>,
    ) -> Result<(), LegacyIssue> {
        for bytes in self.0.borrow().iter() {
            emit(LegacyCacheCertificate::decode(bytes)?)?;
        }
        Ok(())
    }
}
fn persist_certificate(
    job: &mut LegacyAssociationPreparation,
    certificates: &Certificates,
    certificate: LegacyCacheCertificate,
) -> Result<(), LegacyIssue> {
    let mut bytes = [0; LEGACY_CERTIFICATE_BYTES];
    certificate.encode(&mut bytes);
    let certificate = LegacyCacheCertificate::decode(&bytes)?;
    let checkpoint = job.checkpoint_after_cache()?;
    let mut checkpoint_bytes = [0; LEGACY_CHECKPOINT_BYTES];
    checkpoint.encode(&mut checkpoint_bytes);
    let _ = LegacyCheckpoint::decode(&checkpoint_bytes)?;
    certificates.0.borrow_mut().push(bytes);
    job.acknowledge_cache(certificate.digest()?)
}
struct Fixture {
    root: PathBuf,
    layout: ManagedLayout,
    domain: ReferenceDomain,
    database: PathBuf,
    manifest: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let root =
            std::env::temp_dir().join(format!("legacy-association-{}", managed_generation_id()));
        std::fs::create_dir(&root).unwrap();
        let root = std::fs::canonicalize(root).unwrap();
        std::fs::create_dir(root.join("src")).unwrap();
        std::fs::write(root.join("src/a.rs"), b"pub fn alpha(v:i64)->i64{v+1}\n").unwrap();
        std::fs::write(root.join("src/b.rs"), b"pub struct Beta{pub value:i64}\n").unwrap();
        let layout = ManagedLayout::new(root.join("storage"));
        let fresh = create_fresh_reference_root(layout.storage_root())
            .unwrap()
            .unwrap();
        layout.ensure_roots().unwrap();
        let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
        let domain = ReferenceDomain::managed(&layout).unwrap();
        assert!(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap());
        drop(writer);
        let database = root.join("graph.ldb");
        let manifest = root.join("manifest.json");
        let mutation = ReferenceMutation::begin_in_domain(&domain).unwrap();
        let request:NativeSyntaxMaterializationRequest=serde_json::from_value(serde_json::json!({"source_root":root,"repository_label":root.file_name().unwrap().to_str().unwrap(),"mode":"full","parser_version":"legacy-association-test","manifest_schema_version":5,"ontology":"code_ontology_v1","profiles":[],"excluded_parts":[],"artifact_root":layout.artifacts_root(),"db_path":database,"include_fts":false,"staging_dir":root.join("native-staging"),"parallel":false,"spill_chunk_mib":1,"max_parallelism":1,"atomic_rebuild":false})).unwrap();
        let response = crate::execute_materialization_pipeline(&request).unwrap();
        let files = response
            .materialized_entries
            .into_iter()
            .map(|(path, entry)| (path, entry.compact()))
            .collect();
        let value = NativeManifest {
            schema_version: 5,
            ontology: request.ontology,
            parser_version: request.parser_version,
            graph_build_digest: response.graph_build_digest,
            search_backend: response.search_backend,
            files,
        };
        std::fs::write(&manifest, serde_json::to_vec(&value).unwrap()).unwrap();
        drop(mutation);
        Self {
            root,
            layout,
            domain,
            database,
            manifest,
        }
    }
    fn epoch(&self) -> ReferenceEpoch {
        match observe_reference_epoch(&self.domain).unwrap() {
            EpochObservation::Verified(e) => e,
            e => panic!("{e:?}"),
        }
    }
    fn job(&self, memory: &CleanupMemory) -> Result<LegacyAssociationPreparation, LegacyIssue> {
        let root = RootedDirectory::open_readonly_root(
            &self.layout.artifacts_root(),
            path_identity(&self.layout.artifacts_root()).unwrap(),
        )
        .unwrap();
        LegacyAssociationPreparation::new(
            File::open(&self.database).unwrap(),
            File::open(&self.manifest).unwrap(),
            root,
            &self.layout.artifacts_root(),
            &self.root,
            self.epoch(),
            memory,
        )
    }
    fn complete(&self, memory: &CleanupMemory) -> Result<LegacyAssociation, LegacyIssue> {
        let mut job = self.job(memory)?;
        let certificates = Certificates::default();
        for _ in 0..16 {
            match job.advance_with_certificates(&self.domain, memory, &|| false, &certificates)? {
                LegacyProgress::Complete(f) => return Ok(f),
                LegacyProgress::Pending => {}
                LegacyProgress::CacheValidated(certificate) => {
                    persist_certificate(&mut job, &certificates, certificate)?
                }
            }
        }
        panic!("bounded fixture did not complete")
    }
    fn first_cache(&self) -> PathBuf {
        let manifest: NativeManifest =
            serde_json::from_slice(&std::fs::read(&self.manifest).unwrap()).unwrap();
        let key = manifest
            .files
            .values()
            .next()
            .unwrap()
            .artifact_key
            .as_ref()
            .unwrap();
        self.layout
            .artifacts_root()
            .join(&key[..2])
            .join(key)
            .join("partition.json")
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn dc_legacy_actual_native_association_restart_and_backup_keep_three_payload_fds() {
    use std::os::unix::fs::MetadataExt;
    let f = Fixture::new();
    let manifest: NativeManifest =
        serde_json::from_slice(&std::fs::read(&f.manifest).unwrap()).unwrap();
    let selected_key = manifest
        .files
        .values()
        .next()
        .unwrap()
        .artifact_key
        .as_ref()
        .unwrap();
    let canonical = f
        .layout
        .artifacts_root()
        .join(&selected_key[..2])
        .join(selected_key);
    let backup_name = format!(".replaced-{selected_key}-1");
    let backup = canonical.parent().unwrap().join(&backup_name);
    let mutation = ReferenceMutation::begin_in_domain(&f.domain).unwrap();
    std::fs::rename(&canonical, &backup).unwrap();
    drop(mutation);
    let address = crate::storage::maintenance::collection::backup::BackupAddress::parse(
        backup_name.as_bytes(),
    )
    .unwrap();
    let mut paths = vec![f.database.clone(), f.manifest.clone()];
    for entry in manifest.files.values() {
        let key = entry.artifact_key.as_ref().unwrap();
        paths.push(if key == selected_key {
            backup.join("partition.json")
        } else {
            f.layout
                .artifacts_root()
                .join(&key[..2])
                .join(key)
                .join("partition.json")
        });
    }
    // fdescfs reports its own device number on macOS while preserving the
    // actual inode/size/times. All uniquely created fixture payloads are on
    // one filesystem; matching these facts counts the real open handles,
    // including duplicates, without opening/duplicating a payload descriptor.
    let payloads: Vec<_> = paths
        .iter()
        .map(|path| {
            let m = std::fs::metadata(path).unwrap();
            (m.ino(), m.len(), m.mtime(), m.mtime_nsec())
        })
        .collect();
    let count = || {
        let table = if cfg!(target_os = "linux") {
            "/proc/self/fd"
        } else {
            "/dev/fd"
        };
        std::fs::read_dir(table)
            .unwrap()
            .filter_map(Result::ok)
            .filter_map(|entry| std::fs::metadata(entry.path()).ok())
            .filter(|m| {
                m.is_file() && payloads.contains(&(m.ino(), m.len(), m.mtime(), m.mtime_nsec()))
            })
            .count()
    };
    let peak = std::cell::Cell::new(0);
    let cancel = || {
        let live = count();
        peak.set(peak.get().max(live));
        assert!(
            live <= 3,
            "actual aggregate payload FD count {live} exceeds 3"
        );
        false
    };
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let initial_floor = memory.used();
    let mut job = f.job(&memory).unwrap();
    job.select_backup_cache(address.key(), address.name())
        .unwrap();
    assert_eq!(
        count(),
        2,
        "OS probe must observe the actual retained source pair"
    );
    let certificates = Certificates::default();
    let mut association = None;
    let mut restarted = 0;
    for _ in 0..32 {
        match job
            .advance_with_certificates(&f.domain, &memory, &cancel, &certificates)
            .unwrap()
        {
            LegacyProgress::Pending => {}
            LegacyProgress::CacheValidated(certificate) => {
                persist_certificate(&mut job, &certificates, certificate).unwrap();
                let checkpoint = job.checkpoint().unwrap();
                let (database, manifest) = job.into_source_handles();
                job = LegacyAssociationPreparation::restore(
                    database,
                    manifest,
                    RootedDirectory::open_readonly_root(
                        &f.layout.artifacts_root(),
                        path_identity(&f.layout.artifacts_root()).unwrap(),
                    )
                    .unwrap(),
                    &f.layout.artifacts_root(),
                    &f.root,
                    checkpoint,
                    &memory,
                )
                .unwrap();
                restarted += 1;
            }
            LegacyProgress::Complete(value) => {
                association = Some(value);
                break;
            }
        }
        cancel();
    }
    assert_eq!(restarted, 2);
    let association = association.expect("actual native/manifest/backup join must complete");
    let (database, manifest) = job.into_source_handles();
    let prepared = crate::storage::maintenance::collection::backup::prepare_backup(
        crate::storage::maintenance::collection::backup::BackupSource {
            address,
            association,
            database,
            manifest,
        },
        &f.domain,
        &f.epoch(),
        &memory,
        &cancel,
    )
    .unwrap();
    assert_eq!(count(), 3);
    assert_eq!(peak.get(), 3);
    drop(prepared);
    assert_eq!(count(), 0);
    assert_eq!(memory.used(), initial_floor);
    assert!(memory.peak() <= memory.limit());
}

#[test]
fn dc_legacy_real_public_producer_without_receipts_has_complete_native_association() {
    let f = Fixture::new();
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let facts = f.complete(&memory).unwrap();
    assert_eq!(facts.cache_count(), 2);
    assert!(facts.cache_loader_usable());
    let root = RootedDirectory::open_readonly_root(
        &f.layout.artifacts_root(),
        path_identity(&f.layout.artifacts_root()).unwrap(),
    )
    .unwrap();
    assert!(facts.matches(
        &File::open(&f.database).unwrap(),
        &File::open(&f.manifest).unwrap(),
        &root
    ));
    assert!(memory.peak() <= 8 * 1024 * 1024);
}
#[test]
fn dc_legacy_manifest_projection_rejects_duplicate_required_fields() {
    let f = Fixture::new();
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let project = |bytes: &[u8]| {
        std::fs::write(&f.manifest, bytes).unwrap();
        project_manifest(&File::open(&f.manifest).unwrap(), &memory, &|| false)
    };
    assert!(project(
        br#"{"schema_version":5,"ontology":"schema","parser_version":"legacy","files":{}}"#,
    )
    .is_ok());
    assert!(
        matches!(
            project(br#"{"schema_version":5,"schema_version":5,"ontology":"schema","parser_version":"legacy","files":{}}"#),
            Err(LegacyIssue::Unknown)
        ),
        "a repeated required field cannot certify the manifest"
    );
}

#[test]
fn dc_legacy_cache_projection_rejects_a_duplicate_entry() {
    let fixture = Fixture::new();
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let manifest = File::open(&fixture.manifest).unwrap();
    let range = project_manifest(&manifest, &memory, &|| false).unwrap();
    let entry = ManifestCursor::new(&manifest, range, &memory)
        .unwrap()
        .next(&manifest, &memory, &|| false)
        .unwrap()
        .unwrap();
    let source = FileSource {
        file: &manifest,
        len: manifest.metadata().unwrap().len(),
    };
    let hex_key = hex(entry.key);
    let name = std::str::from_utf8(&hex_key).unwrap();
    let path = fixture
        .layout
        .artifacts_root()
        .join(&name[..2])
        .join(name)
        .join("partition.json");
    let original = std::fs::read(&path).unwrap();
    let project = |bytes: &[u8]| {
        std::fs::write(&path, bytes).unwrap();
        let file = File::open(&path).unwrap();
        let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).unwrap();
        project_cache(
            &CacheBinding {
                file: &file,
                stamp,
                key: entry.key,
                manifest: &source,
                expected: entry,
                repository: fixture.root.as_os_str().as_encoded_bytes(),
                label: fixture.root.file_name().unwrap().as_encoded_bytes(),
            },
            &memory,
            &|| false,
            CacheRows {
                ordinal: &mut 0,
                emit: &mut |_| Ok(()),
            },
        )
    };
    assert!(project(&original).is_ok());

    let marker = b"\"entry\":";
    let start = original
        .windows(marker.len())
        .position(|window| window == marker)
        .unwrap();
    let value = start + marker.len();
    let mut stream =
        serde_json::Deserializer::from_slice(&original[value..]).into_iter::<serde_json::Value>();
    stream.next().unwrap().unwrap();
    let end = value + stream.byte_offset();
    let mut duplicate = original[..end].to_vec();
    duplicate.push(b',');
    duplicate.extend_from_slice(&original[start..]);
    assert!(
        matches!(project(&duplicate), Err(LegacyIssue::Unknown)),
        "a duplicate cache entry must be rejected before it can replace the first"
    );
}

#[test]
fn dc_legacy_manifest_and_cache_substitution_never_mint_association() {
    let f = Fixture::new();
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let original = std::fs::read(&f.manifest).unwrap();
    let mut value: serde_json::Value = serde_json::from_slice(&original).unwrap();
    value["files"]["src/a.rs"]["content_hash"] = "foreign".into();
    let mutation = ReferenceMutation::begin_in_domain(&f.domain).unwrap();
    std::fs::write(&f.manifest, serde_json::to_vec(&value).unwrap()).unwrap();
    drop(mutation);
    assert!(matches!(f.complete(&memory), Err(LegacyIssue::Unknown)));
    let mutation = ReferenceMutation::begin_in_domain(&f.domain).unwrap();
    std::fs::write(&f.manifest, original).unwrap();
    let cache = f.first_cache();
    std::fs::write(cache, b"{}").unwrap();
    drop(mutation);
    assert!(f.complete(&memory).is_err());
}
#[test]
fn dc_legacy_catalog_refuses_a_renamed_native_property() {
    let f = Fixture::new();
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let mut bytes = std::fs::read(&f.database).unwrap();
    let source = Slice(&bytes);
    recognize_catalog(&source, &memory, &|| false).unwrap();

    let mut property = None;
    native::trace_native_catalog43(&source, &memory, &mut |event| {
        if let NativeCatalogEvent::Property { name, .. } = event {
            if raw_equal(&source, name, b"content_hash").unwrap() {
                property = Some(name.start);
            }
        }
        Ok(())
    })
    .unwrap();
    bytes[property.unwrap() as usize] = b'X';
    assert!(
        matches!(
            recognize_catalog(&Slice(&bytes), &memory, &|| false),
            Err(LegacyIssue::Unknown)
        ),
        "the native catalog must bind the property name as well as its type and position"
    );
}

#[test]
fn dc_legacy_database_catalog_and_source_root_substitution_are_unknown() {
    let f = Fixture::new();
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let file = File::open(&f.database).unwrap();
    let source = FileSource {
        file: &file,
        len: file.metadata().unwrap().len(),
    };
    let mut property = None;
    native::trace_native_catalog43(&source, &memory, &mut |event| {
        if let NativeCatalogEvent::Property { name, .. } = event {
            if raw_equal(&source, name, b"content_hash").unwrap() {
                property = Some(name.start);
            }
        }
        Ok(())
    })
    .unwrap();
    let mut bytes = std::fs::read(&f.database).unwrap();
    bytes[property.unwrap() as usize] = b'X';
    let mutation = ReferenceMutation::begin_in_domain(&f.domain).unwrap();
    std::fs::write(&f.database, bytes).unwrap();
    drop(mutation);
    assert!(f.complete(&memory).is_err());
    let foreign = Fixture::new();
    let bytes = std::fs::read(&foreign.database).unwrap();
    let mutation = ReferenceMutation::begin_in_domain(&f.domain).unwrap();
    std::fs::write(&f.database, bytes).unwrap();
    drop(mutation);
    assert!(f.complete(&memory).is_err());
}
#[test]
fn dc_legacy_original_epoch_cancellation_and_cap_fail_closed() {
    let f = Fixture::new();
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let mut job = f.job(&memory).unwrap();
    let mutation = ReferenceMutation::begin_in_domain(&f.domain).unwrap();
    drop(mutation);
    assert!(matches!(
        job.advance(&f.domain, &memory, &|| false),
        Err(LegacyIssue::Changed)
    ));
    let mut job = f.job(&memory).unwrap();
    assert!(matches!(
        job.advance(&f.domain, &memory, &|| true),
        Err(LegacyIssue::Cancelled)
    ));
    let tiny = CleanupMemory::new(1024).unwrap();
    assert!(matches!(f.job(&tiny), Err(LegacyIssue::Resource(_))));
}
#[test]
fn dc_legacy_cache_change_after_certification_invalidates_final_join() {
    let f = Fixture::new();
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let mut job = f.job(&memory).unwrap();
    let certificates = Certificates::default();
    assert!(matches!(
        job.advance_with_certificates(&f.domain, &memory, &|| false, &certificates)
            .unwrap(),
        LegacyProgress::Pending
    ));
    let certificate = match job
        .advance_with_certificates(&f.domain, &memory, &|| false, &certificates)
        .unwrap()
    {
        LegacyProgress::CacheValidated(c) => c,
        _ => panic!("expected one validated cache"),
    };
    persist_certificate(&mut job, &certificates, certificate).unwrap();
    let mut bytes = std::fs::read(f.first_cache()).unwrap();
    bytes.push(b' ');
    std::fs::write(f.first_cache(), bytes).unwrap();
    let mut rejected = false;
    for _ in 0..8 {
        match job.advance_with_certificates(&f.domain, &memory, &|| false, &certificates) {
            Ok(LegacyProgress::Pending) => {}
            Ok(LegacyProgress::CacheValidated(c)) => {
                persist_certificate(&mut job, &certificates, c).unwrap()
            }
            Ok(LegacyProgress::Complete(_)) => panic!("changed certified cache accepted"),
            Err(_) => {
                rejected = true;
                break;
            }
        }
    }
    assert!(rejected);
}
#[test]
fn dc_legacy_durable_checkpoint_resumes_after_one_payload_without_relabeling_epoch() {
    let f = Fixture::new();
    let memory = CleanupMemory::new(8 * 1024 * 1024).unwrap();
    let certificates = Certificates::default();
    let mut job = f.job(&memory).unwrap();
    assert!(matches!(
        job.advance_with_certificates(&f.domain, &memory, &|| false, &certificates)
            .unwrap(),
        LegacyProgress::Pending
    ));
    let certificate = match job
        .advance_with_certificates(&f.domain, &memory, &|| false, &certificates)
        .unwrap()
    {
        LegacyProgress::CacheValidated(c) => c,
        _ => panic!("expected one cache"),
    };
    let checkpoint = job.checkpoint_after_cache().unwrap();
    let context = checkpoint.context_digest();
    let original_epoch = checkpoint.source_epoch().clone();
    let mut checkpoint_bytes = [0; LEGACY_CHECKPOINT_BYTES];
    checkpoint.encode(&mut checkpoint_bytes);
    persist_certificate(&mut job, &certificates, certificate).unwrap();
    std::fs::write(f.root.join("checkpoint.bin"), checkpoint_bytes).unwrap();
    drop(job);
    let bytes: [u8; LEGACY_CHECKPOINT_BYTES] = std::fs::read(f.root.join("checkpoint.bin"))
        .unwrap()
        .try_into()
        .unwrap();
    let checkpoint = LegacyCheckpoint::decode(&bytes).unwrap();
    assert_eq!(checkpoint.certified_cache_count(), 1);
    assert_eq!(checkpoint.source_epoch(), &original_epoch);
    assert_eq!(checkpoint.context_digest(), context);
    let root = RootedDirectory::open_readonly_root(
        &f.layout.artifacts_root(),
        path_identity(&f.layout.artifacts_root()).unwrap(),
    )
    .unwrap();
    let mut job = LegacyAssociationPreparation::restore(
        File::open(&f.database).unwrap(),
        File::open(&f.manifest).unwrap(),
        root,
        &f.layout.artifacts_root(),
        &f.root,
        checkpoint,
        &memory,
    )
    .unwrap();
    let mut complete = None;
    for _ in 0..10 {
        match job
            .advance_with_certificates(&f.domain, &memory, &|| false, &certificates)
            .unwrap()
        {
            LegacyProgress::Pending => {}
            LegacyProgress::CacheValidated(c) => {
                persist_certificate(&mut job, &certificates, c).unwrap()
            }
            LegacyProgress::Complete(facts) => {
                complete = Some(facts);
                break;
            }
        }
    }
    let facts = complete.unwrap();
    assert_eq!(facts.cache_count(), 2);
    assert_eq!(facts.source_epoch(), &original_epoch);
    assert_eq!(certificates.0.borrow().len(), 2);
    for cut in 0..bytes.len() {
        let mut torn = bytes;
        torn[cut..].fill(0);
        if torn != bytes {
            assert!(
                LegacyCheckpoint::decode(&torn).is_err(),
                "checkpoint cut {cut}"
            )
        }
    }
}

#[test]
fn dc_legacy_manifest_cursor_checks_saved_key_order_after_restart() {
    let f = Fixture::new();
    let wire = std::fs::read(&f.manifest).unwrap();
    let manifest: serde_json::Value = serde_json::from_slice(&wire).unwrap();
    let files = manifest["files"].as_object().unwrap();
    assert_eq!(files.len(), 2);
    let mut entries: Vec<_> = files.iter().collect();
    entries.sort_by(|a, b| b.0.cmp(a.0));
    let [(last_key, last_row), (first_key, first_row)] = entries.as_slice() else {
        unreachable!()
    };
    let reversed = format!(
        "{{{}:{last_row},{}:{first_row}}}",
        serde_json::to_string(last_key).unwrap(),
        serde_json::to_string(first_key).unwrap()
    );
    let path = f.root.join("reversed-files.json");
    std::fs::write(&path, &reversed).unwrap();
    let file = File::open(path).unwrap();
    let memory = CleanupMemory::new(32768).unwrap();
    let range = Span {
        start: 0,
        end: reversed.len() as u64,
    };
    let mut cursor = ManifestCursor::new(&file, range, &memory).unwrap();
    assert!(cursor.next(&file, &memory, &|| false).unwrap().is_some());
    let mut resumed =
        ManifestCursor::resume(&file, range, cursor.next_offset, cursor.previous, &memory).unwrap();
    assert!(matches!(
        resumed.next(&file, &memory, &|| false),
        Err(LegacyIssue::Unknown)
    ));
}
