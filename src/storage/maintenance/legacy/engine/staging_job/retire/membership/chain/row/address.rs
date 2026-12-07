use super::StagingRowWitness;

pub(super) fn matches(row: &StagingRowWitness, address: &StagingRowWitness) -> bool {
    row.parent == address.parent
        && row.name == address.name
        && row.name_len == address.name_len
        && row.stamp == address.stamp
        && row.profile == address.profile
}
