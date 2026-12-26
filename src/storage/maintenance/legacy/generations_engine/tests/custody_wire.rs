use super::*;
use crate::storage::maintenance::legacy::generations_engine::custody::{
    completed_cursor, native_payload, validate_native_payload,
};
use crate::storage::maintenance::legacy::guard::checksum;
use crate::storage::maintenance::legacy::stream::{self, LegacyFrameKind};
use crate::storage::maintenance::lifecycle::admission::tests::Fixture;
use crate::storage::maintenance::{CursorAddress, MaintenanceCursor, WorkCategory};

const INSTALLATION: [u8; 32] = [4; 32];

#[test]
fn native_custody_checkpoint_binds_the_member_and_preserves_cursor() {
    let fixture = Fixture::new();
    let job = job(&fixture);
    let source = super::control_wire::checkpoint();
    let version = LegacyClosedVersion::decode_checkpoint(&source).unwrap();
    let header = header(&source);
    let original = LegacyStreamHeader::decode(&header).unwrap();

    let mut cursor = MaintenanceCursor::new(INSTALLATION);
    cursor.inspected(WorkCategory::LegacyNative, CursorAddress([7; 128]));
    let direct_name = job.scope.database_path().file_name().unwrap();
    let mut address = [0; 128];
    address[..direct_name.len()].copy_from_slice(direct_name.as_encoded_bytes());
    cursor.inspected(WorkCategory::DefaultDirect, CursorAddress(address));
    assert_eq!(
        completed_cursor(&job, &original, INSTALLATION).unwrap(),
        cursor.encode()
    );

    let mut encoded = native_payload(&job, version, original, &fixture.memory).unwrap();
    let bytes = encoded.as_mut_slice();
    assert_eq!(bytes.len(), 3968);
    assert_eq!(&bytes[..8], b"CGLGNCP1");
    assert_eq!(&bytes[8..2056], &header);
    assert_eq!(&bytes[2056..2568], &source);
    assert_eq!(bytes[2568], LegacyNativeScope::DefaultDirect as u8);
    assert_eq!(bytes[2569], job.member_len);
    assert_eq!(&bytes[2576..2704], &job.member_name);
    validate_native_payload(bytes, &job, version, &original).unwrap();

    bytes[2576] ^= 1;
    checksum(bytes);
    assert!(
        validate_native_payload(bytes, &job, version, &original).is_err(),
        "an intact checksum cannot authorize a different custody member"
    );
}

fn header(source: &[u8; 512]) -> [u8; 2048] {
    let mut cursor = MaintenanceCursor::new(INSTALLATION);
    cursor.inspected(WorkCategory::LegacyNative, CursorAddress([7; 128]));
    let mut image = [0; 2048];
    image[..8].copy_from_slice(b"CGLEG001");
    image[8] = stream::LegacyStreamKind::Association as u8;
    image[9] = 4;
    image[16..1121].copy_from_slice(&cursor.encode());
    image[1128..1640].copy_from_slice(source);
    image[1640..1672].fill(6);
    image[1784] = LegacyFrameKind::AssociationCheckpoint as u8;
    checksum(&mut image);
    image
}

fn job(fixture: &Fixture) -> Job {
    let pair = crate::storage::inventory::default_direct(&fixture.target);
    let artifact = fixture.target.state_root.join("artifacts");
    std::fs::create_dir(&artifact).unwrap();
    std::fs::write(&pair.database, b"legacy native fixture").unwrap();
    std::fs::write(&pair.manifest, b"{}").unwrap();
    let binding = admission::prepare_target_binding(&fixture.target, &fixture.memory).unwrap();
    let scope = scope_box(
        &fixture.target,
        &binding,
        LegacyNativeScope::DefaultDirect,
        fixture.layout.storage_root(),
        &fixture.target.state_root,
        &artifact,
        &fixture.memory,
    )
    .unwrap();
    let name = b"gen-legacy-fixture";
    let mut member_name = [0; 128];
    member_name[..name.len()].copy_from_slice(name);
    Job {
        mode: LegacyNativeScope::DefaultDirect,
        scope,
        owner: None,
        cohort: None,
        automatic: None,
        member: fixture.target.state_root.clone(),
        storage: fixture.layout.storage_root().to_owned(),
        member_name,
        member_len: name.len() as u8,
        proof: None,
        current: None,
    }
}
