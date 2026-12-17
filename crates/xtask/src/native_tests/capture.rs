use super::*;

impl CapturedCli {
    pub(super) fn copy(source: &Path, name: &str) -> Result<Self, String> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let directory =
            env::temp_dir().join(format!("native-test-cli-{}-{nanos}", std::process::id()));
        fs::create_dir(&directory).map_err(|e| e.to_string())?;
        let captured = Self {
            executable: directory.join(name),
            directory,
        };
        fs::copy(source, &captured.executable).map_err(|e| e.to_string())?;
        if sha256_file(source)? != sha256_file(&captured.executable)? {
            return Err("captured native CLI copy differs from the compiler artifact".into());
        }
        Ok(captured)
    }
}
impl Drop for CapturedCli {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.directory);
    }
}
