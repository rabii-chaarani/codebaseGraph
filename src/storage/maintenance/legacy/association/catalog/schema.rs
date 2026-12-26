pub(in crate::storage::maintenance::legacy::association) mod endpoints;
mod fields;
pub(in crate::storage::maintenance::legacy::association) use crate::storage::maintenance::legacy::tables;

pub(super) use fields::property;

use tables::COLUMN_TABLES;
pub(super) use tables::NODE_TABLES;

pub(super) fn property_count(index: usize) -> usize {
    if index < COLUMN_TABLES {
        17 + usize::from(tables::TABLE_NAMES[index] == "File")
    } else if index < NODE_TABLES {
        10
    } else {
        2
    }
}
