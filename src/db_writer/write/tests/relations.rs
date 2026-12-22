use super::*;

const DEFINITION: &str = "CREATE REL TABLE IF NOT EXISTS `FROM_Links`(FROM Thing TO Thing)";

#[test]
fn generated_schema_keeps_the_repeated_table_index_and_fts_boundaries() {
    let (root, mut input) = request(2);
    input.schema_statements.insert(1, DEFINITION.to_owned());
    let mut observed = vec![];
    let relations = relations::extract(&mut input);
    let result = isolate::run(&input, relations, |_, phase| {
        observed.push(phase);
        Ok(observed.len() as u64)
    })
    .unwrap();
    assert!(matches!(observed.as_slice(), [
        LadybugWritePhase::Schema{ statements: first, .. },
        LadybugWritePhase::Copy{ index: 0, .. },
        LadybugWritePhase::Index{..},
        LadybugWritePhase::Copy{ index: 1, .. },
        LadybugWritePhase::Schema{ statements: late, .. },
        LadybugWritePhase::Copy{ index: 2, .. },
        LadybugWritePhase::PostCopy{..}
    ] if first.len()==1 && late==&[DEFINITION]));
    assert_eq!(result.high_water_bytes, 7);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_relation_definition_stops_before_connectors() {
    let (root, mut input) = request(1);
    input.schema_statements.insert(1, DEFINITION.to_owned());
    let relations = relations::extract(&mut input);
    let mut calls = 0;
    let result = isolate::run(&input, relations, |_, phase| {
        calls += 1;
        if matches!(phase, LadybugWritePhase::Schema { statements, .. } if statements == [DEFINITION])
        {
            return Err(NativeError::Database(
                "disk full during relation creation".into(),
            ));
        }
        Ok(1)
    });
    assert_eq!(
        result.unwrap_err().to_string(),
        "disk full during relation creation"
    );
    assert_eq!(calls, 4);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn schema_without_connector_loads_still_creates_relationships() {
    let (_, mut input) = request(1);
    input.copy_statements.truncate(1);
    input.schema_statements.insert(1, DEFINITION.to_owned());
    let original = input.schema_statements.clone();
    assert!(relations::extract(&mut input).is_empty());
    assert_eq!(input.schema_statements, original);
}
