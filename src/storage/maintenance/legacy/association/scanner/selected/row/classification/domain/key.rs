use super::Domain;

pub(in super::super::super) fn prefix(domain: Domain) -> &'static [u8] {
    match domain {
        Domain::Repository => b"Repository",
        Domain::SourceRoot => b"SourceRoot",
        Domain::File => b"File",
        Domain::Contains => b"edge",
    }
}
