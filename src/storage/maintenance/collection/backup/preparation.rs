use crate::storage::maintenance::collection::backup::{BackupWork, FixedControlError, MemoryBox};

mod interface;
mod ready;
mod request;
mod run;
mod selection;

pub(crate) use interface::prepare_work;
use request::Request;

type Outcome = Result<Option<MemoryBox<BackupWork>>, FixedControlError>;
