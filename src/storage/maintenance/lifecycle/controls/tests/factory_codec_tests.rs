use super::*;
use crate::storage::locks::FileIdentity;
#[test]
fn dc_control_binding_modes_are_explicit_and_reserve_unknown_bytes() {
    let id = FileIdentity::from_fixed_words(5, 7);
    let mut binding = PublisherBinding {
        root: id,
        coordination: id,
        data: [id, id],
        selector: id,
        stream: None,
        incarnation: [3; 32],
    };
    let mut bytes = [0; BINDING_BYTES];
    binding.encode(&mut bytes).unwrap();
    assert_eq!(PublisherBinding::decode(&bytes).unwrap(), binding);
    binding.stream = Some(FileIdentity::from_fixed_words(0, 0));
    binding.encode(&mut bytes).unwrap();
    assert_eq!(
        PublisherBinding::decode(&bytes).unwrap().stream,
        binding.stream
    );
    bytes[128..136].copy_from_slice(&2u64.to_le_bytes());
    finish(&mut bytes);
    assert!(PublisherBinding::decode(&bytes).is_err());
    binding.stream = None;
    binding.encode(&mut bytes).unwrap();
    bytes[136] = 1;
    finish(&mut bytes);
    assert!(PublisherBinding::decode(&bytes).is_err());
    binding.encode(&mut bytes).unwrap();
    bytes[200] = 1;
    finish(&mut bytes);
    assert!(PublisherBinding::decode(&bytes).is_err());
    assert_eq!(std::mem::size_of::<PublicationFactoryScratch>(), 7432);
}
