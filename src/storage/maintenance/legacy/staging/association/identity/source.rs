mod read;

pub(in crate::storage::maintenance::legacy::staging::association) struct Slice<'a>(
    pub(in crate::storage::maintenance::legacy::staging::association) &'a [u8],
);
