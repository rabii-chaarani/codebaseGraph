use super::{io, locks, staging_profile, File, FileIdentity, RootedDirectory};

/// Real program payload fixture only. This copies actual successful public
/// producer COPY/JSON outputs; no receipt, authority, DB or manifest is made up.
pub(crate) struct CopiedOrphanStagingFixture {
    pub(crate) directory: std::path::PathBuf,
    pub(crate) payloads: Vec<std::path::PathBuf>,
}
pub(crate) fn copy_public_orphan_staging_fixture(
    repository: &std::path::Path,
    storage: &std::path::Path,
) -> Result<CopiedOrphanStagingFixture, String> {
    let runs = std::fs::read_dir(storage.join("runs")).map_err(|e| e.to_string())?;
    let staging = runs
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("staging"))
        .find(|path| {
            path.join("repository.json").is_file()
                && path.join("sourceroot.json").is_file()
                && path.join("file.json").is_file()
        })
        .ok_or("actual public producer COPY fixture was not retained")?;
    let directory = repository.join(".codebaseGraph/native-staging");
    std::fs::create_dir(&directory).map_err(|e| e.to_string())?;
    let mut payloads = Vec::new();
    for entry in std::fs::read_dir(staging).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if staging_profile(name.as_bytes()).is_some() {
            let target = directory.join(name);
            std::fs::copy(entry.path(), &target).map_err(|e| e.to_string())?;
            payloads.push(target);
        }
    }
    payloads.sort();
    if payloads.is_empty() {
        return Err("actual public COPY bundle was empty".into());
    }
    if directory.join("graph.ldb").exists()
        || directory.join("manifest.json").exists()
        || directory.join(".origin-registry").exists()
    {
        return Err("fixture unexpectedly contains DB/manifest/modern registry".into());
    }
    Ok(CopiedOrphanStagingFixture {
        directory,
        payloads,
    })
}

/// Noncreating fixture observation of the actual administrative source record;
/// it grants no authority and does not acquire an owner or consume confirmation.
pub(crate) struct LegacyStagingJobObservation {
    pub(crate) member: FileIdentity,
    pub(crate) version: u64,
    pub(crate) job: [u8; 32],
}
pub(crate) fn observe_accepted_staging_job(
    repository: &std::path::Path,
) -> Result<Option<LegacyStagingJobObservation>, String> {
    use crate::storage::maintenance::legacy::guard;
    let path = repository.join(".codebaseGraph");
    let root = RootedDirectory::open_readonly_root(
        &path,
        locks::path_identity(&path).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let open = |name: &[u8]| -> Result<Option<File>, String> {
        match root.open_readonly_file(name) {
            Ok(file) => Ok(Some(file)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    };
    let (Some(gate), Some(state)) = (open(guard::STAGING_GATE)?, open(guard::STAGING_STATE)?)
    else {
        return Ok(None);
    };
    let repository = locks::path_identity(repository).map_err(|e| e.to_string())?;
    if awaiting_first_publication(&root, &state, repository)
        .map_err(|e| format!("staging enrollment: {e:?}"))?
    {
        return Ok(None);
    }
    let observed = observe_publication(&root, &gate, &state)
        .map_err(|e| format!("actual staging source observation: {e:?}"))?;
    if observed.binding.kind != guard::LegacyScopeKind::NativeStaging
        || observed.binding.repository != repository
        || observed.record.database.is_some()
        || observed.record.manifest.is_some()
    {
        return Err("staging source binding differs from actual fixture".into());
    }
    if !matches!(
        observed.record.phase,
        guard::LegacyPhase::Preparing | guard::LegacyPhase::Retiring | guard::LegacyPhase::Removed
    ) || observed.record.job == [0; 32]
    {
        return Ok(None);
    }
    Ok(Some(LegacyStagingJobObservation {
        member: observed.record.member,
        version: observed.record.version,
        job: observed.record.job,
    }))
}

// The first bounded enrollment pass can sync the owner-created capsule
// before publishing any slot. It is not yet an accepted job. A nonempty
// prefix must still pass the ordinary publication and interruption checks.
fn awaiting_first_publication(
    root: &RootedDirectory,
    state: &File,
    repository: FileIdentity,
) -> Result<bool, locks::FixedControlError> {
    use crate::storage::maintenance::legacy::guard;
    if state.metadata()?.len() != guard::SOURCE_CAPSULE_STATE_BYTES {
        return Ok(false);
    }
    let mut prefix = [0; guard::STATE_BYTES as usize];
    locks::read_fixed_range(state, 0, &mut prefix)?;
    if prefix.iter().any(|&byte| byte != 0) {
        return Ok(false);
    }
    let Some(enrollment) = guard::read_creation_capsule(root, state)? else {
        return Ok(false);
    };
    let permission = enrollment.permission;
    Ok(
        enrollment.template.kind == guard::LegacyScopeKind::NativeStaging
            && enrollment.template.repository == repository
            && permission.database.is_none()
            && permission.manifest.is_none()
            && permission.member == root.open_directory_readonly(b"native-staging")?.identity()
            && locks::created_file_nonce(state)? == Some(permission.job),
    )
}

// A bounded maintenance attempt can leave an intent before publishing its slot
// or commit. Keep strict reads for completed publications. For a pending one,
// validate the recovery images and inspect the prior generation without applying it.
fn observe_publication(
    root: &RootedDirectory,
    gate: &File,
    state: &File,
) -> Result<crate::storage::maintenance::legacy::guard::Observation, locks::FixedControlError> {
    use crate::storage::maintenance::{
        collection::budget::CleanupMemory, legacy::guard, MAINTENANCE_MEMORY_BYTES,
    };
    use locks::{FixedControlError, FixedControlProblem};
    match guard::observe_files_named(root, gate, state, guard::STAGING_OWNER) {
        Err(FixedControlError::Invalid(FixedControlProblem::Busy)) => {
            let memory = CleanupMemory::new(MAINTENANCE_MEMORY_BYTES)
                .map_err(FixedControlError::Resource)?;
            let prepared = guard::prepare_source_observation_boxed(
                root,
                gate,
                state,
                guard::STAGING_OWNER,
                &memory,
            )?;
            Ok(*prepared.observed)
        }
        result => result,
    }
}

#[test]
fn staging_job_observation_preserves_commit_across_interrupted_publication() {
    use crate::storage::maintenance::{legacy::guard, lifecycle::controls as codec};
    use std::io::{Seek, SeekFrom, Write};
    let (repo, binding, record) = guard::tests::closed_staging_fixture();
    let read = || observe_accepted_staging_job(&repo).unwrap().unwrap();
    assert_eq!(read().version, 2);
    let path = repo
        .join(".codebaseGraph")
        .join(std::str::from_utf8(guard::STAGING_STATE).unwrap());
    let mut bytes = std::fs::read(&path).unwrap();
    let selector = &mut bytes[guard::SELECTOR as usize..];
    let (commit, intent) = selector.split_at_mut(codec::COMMIT_BYTES);
    let before = codec::decode_commit(commit, &binding.nonce).unwrap();
    let mut slot = [0; codec::SLOT_BYTES];
    let next = guard::Record {
        version: 3,
        phase: guard::LegacyPhase::Retiring,
        ..record
    };
    let fact = codec::encode_slot(&mut slot, &binding.nonce, 3, &next.encode()).unwrap();
    codec::encode_intent(intent, &binding.nonce, before, &slot).unwrap();
    let mut file = File::options().write(true).open(&path).unwrap();
    file.seek(SeekFrom::Start(
        guard::SELECTOR + codec::COMMIT_BYTES as u64,
    ))
    .unwrap();
    file.write_all(intent).unwrap();
    file.sync_all().unwrap();
    let prior = read();
    assert_eq!(
        (prior.version, prior.job, prior.member),
        (2, record.job, record.member)
    );
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    file.seek(SeekFrom::Start(guard::SLOT1)).unwrap();
    file.write_all(&slot).unwrap();
    file.sync_all().unwrap();
    assert_eq!(read().version, 2);
    let commit = &mut [0; codec::COMMIT_BYTES];
    codec::encode_commit(
        commit,
        &binding.nonce,
        codec::CommitFact {
            generation: 3,
            active: 1,
            slot_digest: fact.digest,
        },
    )
    .unwrap();
    file.seek(SeekFrom::Start(guard::SELECTOR)).unwrap();
    file.write_all(commit).unwrap();
    file.sync_all().unwrap();
    assert_eq!(read().version, 3);
    file.write_all(b"!").unwrap();
    file.sync_all().unwrap();
    assert!(observe_accepted_staging_job(&repo).is_err());
    drop(file);
    std::fs::remove_dir_all(repo).unwrap();
}
