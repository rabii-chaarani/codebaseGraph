mod marker_file;
mod publication;

use super::{DirectLayout, NativeError};
use {
    crate::storage::locks::WriterLease,
    crate::storage::maintenance::lifecycle::retirement::marker::component,
    crate::storage::maintenance::lifecycle::retirement::marker::slots::append::append_record,
};

/// Mark the pair from an explicit Direct publication under its actual writer.
pub(crate) fn mark_explicit_direct_rebuild_active(
    layout: &DirectLayout,
    writer: &WriterLease,
) -> Result<(), NativeError> {
    let published = publication::capture(layout, writer)?;
    let (name, key) = component(layout);
    let (mut file, header) = marker_file::open(layout, writer, &published.anchor, &name, key)?;
    append_record(&mut file, header, published.active_record()?)?;
    published.verify_current(layout, writer)
}
