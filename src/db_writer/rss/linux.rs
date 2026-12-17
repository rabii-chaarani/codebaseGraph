use std::io;
pub(crate) fn sample_process_rss(pid: u32) -> io::Result<u64> {
    let proportional_path = format!("/proc/{pid}/smaps_rollup");
    let (contents, field) = match std::fs::read_to_string(&proportional_path) {
        Ok(contents) => (contents, "Pss:"),
        Err(error) if error.kind() == io::ErrorKind::NotFound => (
            std::fs::read_to_string(format!("/proc/{pid}/status"))?,
            "VmRSS:",
        ),
        Err(error) => return Err(error),
    };
    let kib = parse_kib_field(&contents, field)?;
    kib.checked_mul(1024)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "memory sample overflowed u64"))
}

#[cfg(target_os = "linux")]
pub(super) fn parse_kib_field(contents: &str, field: &str) -> io::Result<u64> {
    contents
        .lines()
        .find_map(|line| {
            line.strip_prefix(field)
                .and_then(|value| value.split_whitespace().next())
                .and_then(|value| value.parse::<u64>().ok())
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, format!("{field} is missing")))
}
