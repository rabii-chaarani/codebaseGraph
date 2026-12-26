use super::{FixedControlError, Job, LegacyStreamHeader};
use crate::storage::maintenance::legacy::generations_engine::{Control, INSPECT};

use super::super::cursor::completed_cursor;

pub(super) fn control(
    job: &Job,
    original: &LegacyStreamHeader,
    frame: [u8; 32],
    installation: [u8; 32],
) -> Result<Control, FixedControlError> {
    Ok(Control {
        mode: job.mode,
        stage: INSPECT,
        cache_started: false,
        index: 0,
        source: job.owner.as_ref().unwrap().closed_version(),
        member: job.member_name,
        member_len: job.member_len,
        offset: original.committed_end(),
        frame,
        key: [0; 32],
        stamp: None,
        digest: [0; 32],
        parent: None,
        directory: None,
        cursor: completed_cursor(job, original, installation)?,
    })
}
