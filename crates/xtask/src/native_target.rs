use crate::macos;
use std::env;

pub(crate) const NATIVE_TARGETS: [NativeTarget; 2] =
    [NativeTarget::MacosArm64, NativeTarget::WindowsX86_64];

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum NativeTarget {
    MacosArm64,
    WindowsX86_64,
}

impl NativeTarget {
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "macos-arm64" => Ok(Self::MacosArm64),
            "windows-x86_64" => Ok(Self::WindowsX86_64),
            other => Err(format!("unsupported native target: {other}")),
        }
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::MacosArm64 => "macos-arm64",
            Self::WindowsX86_64 => "windows-x86_64",
        }
    }

    pub(crate) fn binary_names(self) -> (&'static str, &'static str) {
        match self {
            Self::WindowsX86_64 => ("codebase-graph.exe", "k-wiki.exe"),
            _ => ("codebase-graph", "k-wiki"),
        }
    }

    pub(crate) fn host(self) -> (&'static str, &'static str) {
        match self {
            Self::MacosArm64 => ("macos", "aarch64"),
            Self::WindowsX86_64 => ("windows", "x86_64"),
        }
    }

    pub(crate) fn archive_name(self, version: &str) -> String {
        format!("codebase-graph-{version}-{}.tar.gz", self.as_str())
    }

    pub(crate) fn uses_windows_extensions(self) -> bool {
        self == Self::WindowsX86_64
    }

    pub(crate) fn payload_files(self) -> Vec<&'static str> {
        let (graph, wiki) = self.binary_names();
        let mut files = vec![graph, wiki];
        if self == Self::MacosArm64 {
            files.extend(macos::PAYLOAD_FILES);
        }
        files
    }

    pub(crate) fn package_files(self) -> Vec<(&'static str, u32)> {
        let (graph, wiki) = self.binary_names();
        let mut files = vec![(graph, 0o755), (wiki, 0o755)];
        if self == Self::MacosArm64 {
            files.extend(macos::PAYLOAD_FILES.map(|name| (name, 0o644)));
        }
        files.extend([
            ("checksums.txt", 0o644),
            ("install.sh", 0o755),
            ("install.ps1", 0o644),
        ]);
        files
    }
}

pub(crate) fn ensure_native_host(target: NativeTarget) -> Result<(), String> {
    let (expected_os, expected_arch) = target.host();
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
