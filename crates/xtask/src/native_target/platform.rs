use super::NativeTarget;
pub(super) fn host(target: NativeTarget) -> (&'static str, &'static str) {
    match target {
        NativeTarget::MacosArm64 => ("macos", "aarch64"),
        NativeTarget::WindowsX86_64 => ("windows", "x86_64"),
    }
}

impl NativeTarget {
    pub(crate) fn binary_names(self) -> (&'static str, &'static str) {
        match self {
            Self::WindowsX86_64 => ("codebase-graph.exe", "k-wiki.exe"),
            _ => ("codebase-graph", "k-wiki"),
        }
    }

    pub(crate) fn uses_windows_extensions(self) -> bool {
        self == Self::WindowsX86_64
    }
}
