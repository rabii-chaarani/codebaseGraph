use super::super::super::super::{MaintenanceJsonReader, Sequential};
use super::{CleanupMemory, Scanner, Source, StagingIssue, TokenKind};

pub(super) fn whole_json<'a>(
    source: &'a Source<'a>,
    memory: &'a CleanupMemory,
    cancel: &'a dyn Fn() -> bool,
) -> Result<Scanner<'a>, StagingIssue> {
    let reader = MaintenanceJsonReader::new(
        Sequential {
            source,
            offset: 0,
            prefix_array: false,
            cancel,
        },
        memory,
    )?;
    let mut scan = Scanner {
        source,
        reader,
        memory,
        cancel,
        adjustment: None,
    };
    if scan.token()?.kind != TokenKind::ArrayStart {
        return Err(StagingIssue::Unknown);
    }
    Ok(scan)
}
