use crate::storage::maintenance::lifecycle::{
    admission::AdmissionError,
    generations::{
        inventory::evidence_error::EvidenceError, preparation::failure::PreparationError,
    },
};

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
