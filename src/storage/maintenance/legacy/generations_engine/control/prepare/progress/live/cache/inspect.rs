use super::{finish, publish, BoundJob, WorkResult};
use crate::storage::maintenance::legacy::stream::{LegacyStreamHeader, LegacyStreamReplay};

mod file;
mod select;

pub(super) fn prepare(mut bound: BoundJob<'_, '_>, original: LegacyStreamHeader) -> WorkResult {
    let memory = bound.preparation.memory;
    let replay = LegacyStreamReplay::from_header(&bound.metadata, original, memory)?;
    let Some(cert) = select::next(&replay, &bound.verified.control, memory)? else {
        return finish(bound);
    };
    let control = &mut bound.verified.control;
    control.key = cert.key();
    control.cache_started = true;
    file::verify(&mut bound, cert)?;
    publish::control(bound)
}
