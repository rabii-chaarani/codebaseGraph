use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::name::FINAL_NAME;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::name::ORIGIN_NAME;

pub(super) mod count;
use count::MAX_GENERATION_LEAVES;
pub(super) const NAMES: [&[u8]; MAX_GENERATION_LEAVES] = [
    b"graph.ldb",
    b"manifest.json",
    b"metadata.json",
    b"READY",
    b"graph.ldb.wal",
    b"graph.ldb.tmp",
    b"graph.ldb.search.meta.json",
    b"graph.ldb.search.lexicon.bin",
    b"graph.ldb.search.postings.bin",
    b"graph.ldb.search.doc_lengths.bin",
    b"graph.ldb.search.documents.bin",
    b"graph.ldb.search.document_offsets.bin",
    ORIGIN_NAME,
    FINAL_NAME,
];
