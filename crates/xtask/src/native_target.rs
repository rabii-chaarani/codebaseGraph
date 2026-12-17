mod inventory;
mod names;
mod platform;
#[cfg(test)]
mod tests;

use std::env;

pub(crate) const NATIVE_TARGETS: [NativeTarget; 2] =
    [NativeTarget::MacosArm64, NativeTarget::WindowsX86_64];

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum NativeTarget {
    MacosArm64,
    WindowsX86_64,
}

pub(crate) fn ensure_native_host(target: NativeTarget) -> Result<(), String> {
    let (expected_os, expected_arch) = platform::host(target);
    if env::consts::OS == expected_os && env::consts::ARCH == expected_arch {
        Ok(())
    } else {
        Err(format!(
            "target {} requires {expected_os}/{expected_arch}, current host is {}/{}",
            target.as_str(),
            env::consts::OS,
            env::consts::ARCH
        ))
    }
}
