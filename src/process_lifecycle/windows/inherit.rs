use super::*;
pub(in crate::process_lifecycle) fn validate_inherited() -> Result<bool, String> {
    let Some(name) = std::env::var_os(CONTEXT) else {
        return Ok(false);
    };
    let Some(name) = name.to_str() else {
        return Err("invalid inherited job context".into());
    };

    windows_identity::check(name)?;
    let mut member = 0;
    if unsafe { IsProcessInJob(GetCurrentProcess(), null_mut(), &mut member) } == 0 {
        return Err(last("inherited job membership"));
    }
    if member == 0 {
        return Err("inherited Windows job membership is absent".into());
    }
    limits::verify()
}
