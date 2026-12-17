use super::*;
impl Write for StagingOutputFile {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::Tracked(output) => output.write(bytes),
            Self::Plain(output) => output.write(bytes),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::Tracked(output) => output.flush(),
            Self::Plain(output) => output.flush(),
        }
    }
}
