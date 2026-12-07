use {
    crate::storage::maintenance::legacy::stream::protocol::header::extent::StreamCheckpoint,
    crate::storage::maintenance::legacy::stream::protocol::header::extent::StreamExtent,
    crate::storage::maintenance::legacy::stream::protocol::position::StreamPosition,
    crate::storage::maintenance::legacy::stream::protocol::wire::integer::num,
};

pub(super) fn read(bytes: &[u8]) -> StreamExtent {
    StreamExtent {
        physical: StreamPosition {
            offset: num(&bytes[1672..]),
            sequence: num(&bytes[1688..]),
            digest: bytes[1704..1736].try_into().unwrap(),
        },
        committed: StreamPosition {
            offset: num(&bytes[1680..]),
            sequence: num(&bytes[1696..]),
            digest: bytes[1736..1768].try_into().unwrap(),
        },
    }
}

pub(super) fn checkpoint(bytes: &[u8]) -> StreamCheckpoint {
    StreamCheckpoint {
        offset: num(&bytes[1768..]),
        len: num(&bytes[1776..]),
        ack: bytes[1832..1864].try_into().unwrap(),
    }
}
