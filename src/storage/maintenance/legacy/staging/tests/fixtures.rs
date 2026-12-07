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
    let observed = guard::observe_files_named(&root, &gate, &state, guard::STAGING_OWNER)
        .map_err(|e| format!("actual staging source observation: {e:?}"))?;
    if observed.binding.kind != guard::LegacyScopeKind::NativeStaging
        || observed.binding.repository
            != locks::path_identity(repository).map_err(|e| e.to_string())?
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
