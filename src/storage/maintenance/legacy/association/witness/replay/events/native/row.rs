mod field;

use crate::storage::maintenance::inspection::native_projection::{
    NativeSelectedRow, NativeSelectedTable, NativeUnknown,
};
use crate::storage::maintenance::legacy::association::{WitnessEvent, WitnessKey};

pub(super) fn event(row: &NativeSelectedRow) -> Result<WitnessEvent<WitnessKey>, NativeUnknown> {
    let domain = match row.table {
        NativeSelectedTable::Repository => 1,
        NativeSelectedTable::SourceRoot => 2,
        NativeSelectedTable::File => 3,
        NativeSelectedTable::Contains => 4,
    };
    let mut fields = [None; 5];
    for (i, field) in row.fields.iter().enumerate() {
        fields[i] = Some(field::key(
            i,
            field.ok_or(NativeUnknown::UnsupportedLayout)?,
            row.canonical_key,
        )?);
    }
    Ok(WitnessEvent {
        domain,
        native: true,
        ordinal: row.ordinal,
        fields,
    })
}
