use super::*;

pub(super) fn run(
    root_path: &Path,
    root: &RootedDirectory,
    key: &str,
    partition: &GraphPartition,
    lease: Option<&RootPublicationLease<'_, '_>>,
) -> Result<ArtifactWriteOutcome, NativeError> {
    let prefix = prefix::open(root, &key.as_bytes()[..2])?;
    let (staged, prepared) = stage::create(root, key, partition, lease)?;
    let accepted = check(prepared, &staged, root_path, root, key, &prefix)?;
    let candidate = Candidate {
        root_path,
        root,
        prefix: &prefix,
        key,
        temp: &staged.temp,
        payload_identity: staged.payload_identity,
        accepted,
    };
    candidate.commit(
        lease,
        &staged.temp_name,
        staged.payload,
        staged.origin,
        staged.receipt_identity,
    )
}

fn check(
    prepared: stage::Prepared,
    staged: &stage::Staged,
    root_path: &Path,
    root: &RootedDirectory,
    key: &str,
    prefix: &RootedDirectory,
) -> stage::Prepared {
    prepared
        .and_then(|bytes| {
            verify::current(root_path, root, &key.as_bytes()[..2], prefix)?;
            verify_created_shape(
                &staged.temp,
                staged.payload_identity,
                staged.receipt_identity,
            )?;
            Ok(bytes)
        })
        .inspect_err(|_| {
            cleanup_created(
                root,
                &staged.temp,
                staged.temp_name.as_bytes(),
                staged.payload_identity,
                staged.receipt_identity,
            )
        })
}
