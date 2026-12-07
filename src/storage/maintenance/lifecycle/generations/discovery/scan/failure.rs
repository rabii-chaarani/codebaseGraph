use std::io::ErrorKind;

use crate::error::NativeError;

use crate::storage::maintenance::lifecycle::admission::AdmissionError;
use crate::storage::maintenance::lifecycle::generations::discovery::feed::Stop;

pub(super) enum WalkError {
    Io(ErrorKind),
    Cancelled,
    DispositionChanged,
    Admission(AdmissionError),
    Untracked,
    Emit(Stop),
    Observation(NativeError),
}

mod convert;
