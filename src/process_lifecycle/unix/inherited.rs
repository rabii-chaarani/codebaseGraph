use super::*;
pub(super) fn inherited_proof() -> Result<Option<(i32, Launch)>, String> {
    let Some(raw) = std::env::var_os(FD_ENV) else {
        return Ok(None);
    };
    let fd: i32 = raw
        .to_str()
        .ok_or("invalid containment fd")?
        .parse()
        .map_err(err)?;
    let path = std::env::var_os(PROOF_ENV).ok_or("missing containment proof")?;
    let launch: Launch = serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)?;
    let ContainmentProof::UnixFifo { device, inode, .. } = launch.descriptor.proof else {
        return Err("invalid inherited FIFO proof".into());
    };

    writer::verify(fd, device, inode)?;
    Ok(Some((fd, launch)))
}
