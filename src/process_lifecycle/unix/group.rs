use super::*;
pub(in crate::process_lifecycle) fn validate_inherited() -> Result<bool, String> {
    let Some((_, _launch)) = inherited_proof()? else {
        return Ok(false);
    };
    let watch_fd = variable(WATCH_ENV)?;
    let expected_group = variable(GROUP_ENV)?;
    if unsafe { libc::getpgrp() } != expected_group {
        return Err("inherited process group mismatch".into());
    }
    let mut stat = std::mem::MaybeUninit::<libc::stat>::zeroed();
    if unsafe { libc::fstat(watch_fd, stat.as_mut_ptr()) } != 0 {
        return Err("guardian lifetime pipe is closed".into());
    }
    watch::start(watch_fd, expected_group);
    Ok(true)
}
pub(super) fn variable(name: &str) -> Result<i32, String> {
    std::env::var(name).map_err(err)?.parse().map_err(err)
}
