mod custody;
mod detach;
mod dispatch;
mod open;
mod paths;
mod retire;

use super::super::super::FixedFileStamp;
use super::state::Resume;
use paths::Handles;

struct Active<'a> {
    resumed: Resume<'a>,
    handles: Handles,
    stream_stamp: FixedFileStamp,
}
