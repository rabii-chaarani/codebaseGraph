pub(super) fn membership(member: i32) -> Result<(), String> {
    if member == 0 {
        return Err("created process is not in its containment job".into());
    }
    Ok(())
}
