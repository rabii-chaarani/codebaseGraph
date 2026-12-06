use super::SelectedMap;

pub(super) fn bind(maps: &mut [SelectedMap; 4], table: u64, property: u32, column: u32) {
    if let Some(map) = maps.iter_mut().find(|map| map.table == table) {
        for (slot, id) in map.properties.iter().enumerate() {
            if *id == property {
                map.columns[slot] = column;
            }
        }
    }
}
