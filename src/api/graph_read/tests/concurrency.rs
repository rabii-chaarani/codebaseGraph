use lbug::{Connection, Database, SystemConfig};
use std::sync::mpsc::channel;
use std::time::Duration;

fn database() -> Database {
    let db = Database::in_memory(SystemConfig::default().max_num_threads(2)).unwrap();
    Connection::new(&db)
        .unwrap()
        .query("CREATE NODE TABLE T(id INT64 PRIMARY KEY)")
        .unwrap();
    db
}
fn count(c: &Connection<'_>) -> String {
    format!(
        "{:?}",
        c.query("MATCH (n:T) RETURN count(n)")
            .unwrap()
            .next()
            .unwrap()
    )
}

#[test]
fn concurrent_transactions_hold_independent_snapshots() {
    let db = database();
    let (ready, rx) = channel();
    std::thread::scope(|scope| {
        let mut release = Vec::new();
        for _ in 0..4 {
            let (tx, go) = channel();
            release.push(tx);
            let ready = ready.clone();
            let db = &db;
            scope.spawn(move || {
                let reader = Connection::new(db).unwrap();
                reader.query("BEGIN TRANSACTION READ ONLY").unwrap();
                let initial = count(&reader);
                ready.send(()).unwrap();
                go.recv_timeout(Duration::from_secs(30)).unwrap();
                assert_eq!(count(&reader), initial);
                reader.query("COMMIT").unwrap();
                assert_ne!(count(&reader), initial);
            });
        }
        for _ in 0..4 {
            rx.recv_timeout(Duration::from_secs(30)).unwrap();
        }
        write_one(&db);
        for tx in release {
            tx.send(()).unwrap();
        }
    });
}

fn write_one(db: &Database) {
    let writer = Connection::new(db).unwrap();
    writer.query("BEGIN TRANSACTION").unwrap();
    let other = Connection::new(db).unwrap();
    assert!(other
        .query("BEGIN TRANSACTION")
        .is_err_and(|e| e.to_string().contains("Only one write")));
    writer.query("CREATE (:T {id:1})").unwrap();
    writer.query("COMMIT").unwrap();
}

#[test]
fn owner_shares_only_live_read_handles() {
    use super::super::session::ReadPool;
    let pool = ReadPool::default();
    let root = std::env::temp_dir().join(format!("read-pool-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("test.ldb");
    drop(Database::new(&path, SystemConfig::default().max_num_threads(1)).unwrap());
    let first = pool.open(&path).unwrap();
    let second = pool.open(&path).unwrap();
    assert!(std::sync::Arc::ptr_eq(&first, &second));
    drop((first, second));
    assert_eq!(pool.live(), 0);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn parameterless_writes_rejected_before_execution() {
    let root = std::env::temp_dir().join(format!("prepared-read-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("test.ldb");
    drop(Database::new(&path, SystemConfig::default().max_num_threads(1)).unwrap());
    let error = super::super::execute_read_only_query(
        &path,
        "CREATE NODE TABLE T(id INT64 PRIMARY KEY)",
        &Default::default(),
        1,
    )
    .unwrap_err();
    assert!(
        error.contains("failed to prepare graph query") && error.contains("read-only"),
        "{error}"
    );
    std::fs::remove_dir_all(root).unwrap();
}
