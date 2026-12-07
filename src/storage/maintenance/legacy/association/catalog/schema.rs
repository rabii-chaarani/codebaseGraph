pub(in crate::storage::maintenance::legacy::association) mod endpoints;
mod fields;
pub(in crate::storage::maintenance::legacy::association) mod tables;

pub(super) use fields::property;

const COLUMN_TABLES: usize = 37;
pub(super) const NODE_TABLES: usize = 62;

pub(super) fn property_count(index: usize) -> usize {
    if index < COLUMN_TABLES {
        17 + usize::from(tables::TABLE_NAMES[index] == "File")
    } else if index < NODE_TABLES {
        10
    } else {
        2
    }
}
