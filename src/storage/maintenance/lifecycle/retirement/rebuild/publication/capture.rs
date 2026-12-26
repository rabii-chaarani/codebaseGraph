use super::Publication;
use crate::storage::{
    locks::{LockMode, WriterLease},
    maintenance::lifecycle::retirement::{
        invalid,
        marker::{named_writer, root_anchor},
        observation::regular_identity,
        DirectLayout, NativeError,
    },
};

pub(in crate::storage::maintenance::lifecycle::retirement::rebuild) fn capture(
    layout: &DirectLayout,
    writer: &WriterLease,
) -> Result<Publication, NativeError> {
    if !writer.verifies(&layout.writer_lock_path(), LockMode::Exclusive)? {
        return Err(invalid("direct_active_requires_actual_writer"));
    }
    let Some(database) = regular_identity(layout.db_path())? else {
        return Err(invalid("direct_active_database_missing"));
    };
    let Some(manifest) = regular_identity(layout.manifest_path())? else {
        return Err(invalid("direct_active_manifest_missing"));
    };
    let anchor = root_anchor(layout, true)?;
    if named_writer(&anchor, layout)? != writer.identity()? {
        return Err(invalid("direct_active_writer_changed"));
    }
    Ok(Publication {
        anchor,
        database,
        manifest,
    })
}
