//! Bounded transport over the prebound maintenance stream. The admission
//! facade supplies the write authority used to publish prepared steps.
pub(in crate::storage) mod association;
pub(in crate::storage::maintenance::legacy) mod protocol;
mod replay;
mod source;
pub(in crate::storage::maintenance::legacy) mod step;

pub(in crate::storage) use association::AssociationTransportState;
pub(crate) use association::*;
pub(crate) use protocol::*;
pub(crate) use replay::LegacyStreamReplay;
pub(crate) use step::*;
