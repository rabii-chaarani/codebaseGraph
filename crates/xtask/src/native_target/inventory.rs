use super::NativeTarget;

impl NativeTarget {
    pub(crate) fn payload_files(self) -> Vec<&'static str> {
        self.payload_entries()
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    }
    fn payload_entries(self) -> Vec<(&'static str, u32)> {
        let (graph, wiki) = self.binary_names();
        vec![(graph, 0o755), (wiki, 0o755)]
    }
    pub(crate) fn package_files(self) -> Vec<(&'static str, u32)> {
        let mut files = self.payload_entries();
        files.extend([
            ("checksums.txt", 0o644),
            ("install.sh", 0o755),
            ("install.ps1", 0o644),
        ]);
        files
    }
}
