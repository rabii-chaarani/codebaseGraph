use super::super::super::super::super::super::locks::RootedDirectory;
use super::super::super::super::{codec::encode, OriginFacts};
use super::super::super::OriginWriter;
use std::fs::File;
use std::io::Write;

pub(in crate::storage::maintenance_origin::artifact::writer::creation) fn initialize(
    mut file: File,
    facts: OriginFacts,
    stamped: bool,
    directory: &RootedDirectory,
) -> OriginWriter {
    // Retain the creation identity even if optional origin persistence failed.
    let usable = stamped
        && file
            .write_all(&encode(facts))
            .and_then(|_| file.sync_all())
            .and_then(|_| directory.sync_namespace())
            .is_ok();
    OriginWriter {
        file,
        facts,
        usable,
    }
}
