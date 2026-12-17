use super::NativeTarget;
use super::NATIVE_TARGETS;
impl NativeTarget {
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        NATIVE_TARGETS
            .into_iter()
            .find(|item| item.as_str() == value)
            .ok_or_else(|| format!("unsupported native target: {value}"))
    }
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::MacosArm64 => "macos-arm64",
            Self::WindowsX86_64 => "windows-x86_64",
        }
    }

    pub(crate) fn archive_name(self, version: &str) -> String {
        format!("codebase-graph-{version}-{}.tar.gz", self.as_str())
    }
}
