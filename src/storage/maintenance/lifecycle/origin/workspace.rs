#[cfg(test)]
mod completion;
mod creation;
mod facts;
pub(super) mod frame;
mod observe;

#[cfg(test)]
pub(crate) use completion::record_completed_workspace_output;
pub(crate) use creation::*;
pub(crate) use observe::decode_workspace_output_origin;

pub(crate) use facts::*;

#[cfg(all(test, debug_assertions))]
pub(crate) use frame::image::FRAME_BYTES as WORKSPACE_ORIGIN_FRAME_BYTES;
