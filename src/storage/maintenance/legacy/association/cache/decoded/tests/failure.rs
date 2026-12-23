use super::*;
struct Broken<'a>(&'a [u8]);
impl ByteSource for Broken<'_> {
    fn len(&self) -> u64 {
        self.0.len() as u64
    }
    fn read_at(&self, at: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
        if at > 0 {
            return Err(ValidationIssue::Io(io::ErrorKind::PermissionDenied));
        }
        let n = out.len().min(12);
        self.0.read_at(0, &mut out[..n])
    }
}

#[test]
fn frame_input_keeps_the_physical_read_failure() {
    let wire = pack(b"payload that extends beyond the header");
    let memory = CleanupMemory::new(4 * 1024 * 1024).unwrap();
    let broken = Broken(&wire);
    assert!(matches!(
        Spool::open(&broken, &memory, &|| false),
        Err(ValidationIssue::Io(io::ErrorKind::PermissionDenied))
    ));
}

#[cfg(unix)]
#[test]
fn proof_preserves_read_failure_from_write_only_scratch() {
    use crate::storage::maintenance::legacy::association::{validation, LegacyIssue};
    let named = tempfile::NamedTempFile::new().unwrap();
    let source = std::fs::OpenOptions::new()
        .write(true)
        .open(named.path())
        .unwrap();
    let spool = Spool {
        source,
        len: 16,
        cancel: &|| false,
        primary: Primary::new(),
    };
    let memory = CleanupMemory::new(4 * 1024 * 1024).unwrap();
    let result = scan(&Slice(b""), &Some(spool), |source| {
        validation::scan_artifact(source, &memory, &mut |_| Ok(()))?;
        Ok(())
    });
    assert!(matches!(result, Err(LegacyIssue::Io(_))));
}
