use std::{
    io::Write,
    net::{TcpListener, TcpStream},
    thread,
    time::{Duration, Instant},
};
mod frame;
use frame::read_frame;
fn check(ack_budget: Duration) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let payload = br#"{"nonce":"test-capability","command":"START"}"#;
    let server = thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let got = read_frame(&mut s, Instant::now() + Duration::from_millis(100)).unwrap();
        assert_eq!(got, payload);
        let commits = 1;
        thread::sleep(Duration::from_millis(350));
        let ack = s.write_all(b"OK\n");
        println!("server authenticated=true committed={commits} ack={ack:?}");
        commits
    });
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(250)).unwrap();
    s.set_write_timeout(Some(Duration::from_millis(250)))
        .unwrap();
    s.write_all(payload).unwrap();
    s.write_all(b"\n").unwrap();
    let began = Instant::now();
    let result = read_frame(&mut s, Instant::now() + ack_budget);
    println!(
        "ack_budget_ms={} elapsed_ms={} result={result:?}",
        ack_budget.as_millis(),
        began.elapsed().as_millis()
    );
    assert_eq!(server.join().unwrap(), 1);
}
fn main() {
    check(Duration::from_millis(250));
    check(Duration::from_secs(5));
}
#[test]
fn expired_deadline_cannot_be_used_as_a_socket_timeout() {
    assert_eq!(
        frame::remaining(Instant::now()).unwrap_err(),
        "guardian frame deadline expired"
    );
}
