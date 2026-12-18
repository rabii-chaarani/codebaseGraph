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
