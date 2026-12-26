use super::staged::temp_path_for_writer;
use std::path::Path;

#[test]
fn atomic_temp_paths_are_scoped_to_the_writer_process() {
    let target = Path::new("storage/worker.json");

    assert_ne!(
        temp_path_for_writer(target, 41, 1),
        temp_path_for_writer(target, 42, 1)
    );
}
