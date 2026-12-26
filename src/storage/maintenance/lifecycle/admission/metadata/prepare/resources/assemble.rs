mod retain;

use super::super::{
    entries::Captured, image::Images, stream::Stream, AdmissionError, CleanupMemory, MemoryBox,
    PreparedPrivateMetadata, RootOriginBinding,
};
use super::Initial;

pub(in crate::storage::maintenance::lifecycle::admission::metadata::prepare) fn assemble(
    origin: RootOriginBinding,
    initial: Initial,
    observed: Captured,
    images: Images,
    stream: Stream,
    memory: &CleanupMemory,
) -> Result<MemoryBox<PreparedPrivateMetadata>, AdmissionError> {
    let (state, _publisher, _selector) = from_parts(origin, initial, observed, images, stream);
    MemoryBox::new(state, memory).map_err(AdmissionError::Resource)
}

fn from_parts(
    origin: RootOriginBinding,
    initial: Initial,
    observed: Captured,
    images: Images,
    stream: Stream,
) -> (PreparedPrivateMetadata, std::fs::File, std::fs::File) {
    let state = PreparedPrivateMetadata {
        origin,
        coordination_header: observed.header(&origin),
        root: observed.root,
        root_use: observed.root_use,
        cohort: observed.cohort,
        binding: observed.binding,
        selector: observed.slots.selector,
        data: observed.slots.data,
        data_files: observed.slots.data_files,
        stream: stream.entry,
        stream_file: stream.file,
        images: images.bytes,
        read: initial.read,
        scratch: initial.scratch,
        committed: images.committed,
        recovery: images.recovery,
        _retained: retain::resources(initial.binding, initial.epoch, initial.floor),
    };
    (state, observed._publisher_file, images._selector_file)
}
