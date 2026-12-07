mod read;

pub(in crate::storage::maintenance::inspection::validation::artifact) struct SourceReader<
    'a,
    S: ?Sized,
> {
    pub(in crate::storage::maintenance::inspection::validation::artifact) source: &'a S,
    pub(in crate::storage::maintenance::inspection::validation::artifact) offset: u64,
}
