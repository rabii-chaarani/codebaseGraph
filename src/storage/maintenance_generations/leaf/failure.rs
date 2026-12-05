use crate::storage::maintenance_admission::AdmissionError;
use crate::storage::maintenance_generations::inventory::evidence_error::EvidenceError;
use crate::storage::maintenance_generations::preparation::failure::PreparationError;

mod from;
mod local;
mod status;

pub(in crate::storage::maintenance_generations) enum SelectionError {
    Active,
    Unknown,
    Open(std::io::ErrorKind),
    Cancelled,
    Changed,
    Evidence(EvidenceError),
    Preparation(PreparationError),
    Admission(AdmissionError),
}
