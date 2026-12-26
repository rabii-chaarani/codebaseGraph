use super::super::super::super::{scan::Scanner, MaintenanceJsonReader, Sequential, TokenKind};
use super::{CleanupMemory, Source, StagingIssue};

pub(super) fn resume<'a>(
    source: &'a Source<'a>,
    offset: u64,
    memory: &'a CleanupMemory,
    cancel: &'a dyn Fn() -> bool,
) -> Result<Scanner<'a>, StagingIssue> {
    let resumed = offset != 0;
    let reader = MaintenanceJsonReader::new(
        Sequential {
            source,
            offset,
            prefix_array: resumed,
            cancel,
        },
        memory,
    )?;
    let mut scan = Scanner {
        source,
        reader,
        memory,
        cancel,
        adjustment: offset.checked_sub(1),
    };
    if scan.token()?.kind != TokenKind::ArrayStart {
        return Err(StagingIssue::Unknown);
    }
    Ok(scan)
}
