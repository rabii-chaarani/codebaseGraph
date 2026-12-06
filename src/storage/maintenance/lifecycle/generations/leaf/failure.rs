use crate::storage::maintenance::lifecycle::admission::AdmissionError;
use crate::storage::maintenance::lifecycle::generations::inventory::evidence_error::EvidenceError;
use crate::storage::maintenance::lifecycle::generations::preparation::failure::PreparationError;

mod from;
mod local;
mod status;

pub(in crate::storage::maintenance::lifecycle::generations) enum SelectionError {
    Active,
    Unknown,
    Open(std::io::ErrorKind),
    Cancelled,
    Changed,
    Evidence(EvidenceError),
    Preparation(PreparationError),
    Admission(AdmissionError),
}
