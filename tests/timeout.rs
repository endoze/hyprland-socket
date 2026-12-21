//! The time limit on the blocking client's requests.

use hyprland_socket::{Error, Result, Socket};
use rustix::net::{AddressFamily, SocketAddrUnix, SocketType, bind, listen, socket};
use std::fmt::Debug;
use std::io::{ErrorKind, Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::thread;
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// The limit the tests set.
const LIMIT: Duration = Duration::from_millis(100);

/// Long enough that only a limit that does not work takes it.
const TOO_LONG: Duration = Duration::from_secs(5);

/// A directory with a command socket that `serve` answers one client of.
fn command_socket(serve: impl FnOnce(UnixStream) + Send + 'static) -> TempDir {
  let dir = tempfile::tempdir().unwrap();
  let listener = UnixListener::bind(dir.path().join(".socket.sock")).unwrap();

  thread::spawn(move || serve(listener.accept().unwrap().0));

  dir
}

/// Checks that `call` runs out of time once [`LIMIT`] has passed.
#[track_caller]
fn assert_times_out<T: Debug>(call: impl FnOnce() -> Result<T>) {
  let started = Instant::now();
  let result = call();
  let took = started.elapsed();

  assert!(
    matches!(&result, Err(Error::Io(err)) if err.kind() == ErrorKind::TimedOut),
    "{result:?}"
  );
  assert!(took >= LIMIT && took < TOO_LONG, "{took:?}");
}

#[test]
fn a_request_without_a_reply_times_out() {
  let dir = command_socket(|stream| {
    thread::sleep(TOO_LONG);
    drop(stream);
  });

  assert_times_out(|| Socket::new(dir.path()).timeout(LIMIT).request("version"));
}

#[test]
fn the_limit_covers_the_whole_reply_and_not_each_part() {
  let dir = command_socket(|mut stream| {
    while stream.write_all(b"x").is_ok() {
      thread::sleep(LIMIT / 10);
    }
  });

  assert_times_out(|| Socket::new(dir.path()).timeout(LIMIT).request("version"));
}

#[test]
fn a_request_hyprland_does_not_read_times_out() {
  let dir = command_socket(|stream| {
    thread::sleep(TOO_LONG);
    drop(stream);
  });
  let request = "x".repeat(8 << 20);

  assert_times_out(|| Socket::new(dir.path()).timeout(LIMIT).request(&request));
}

#[test]
fn connecting_times_out_while_the_queue_is_full() {
  let dir = tempfile::tempdir().unwrap();
  let path = dir.path().join(".socket.sock");
  let listener = socket(AddressFamily::UNIX, SocketType::STREAM, None).unwrap();

  bind(&listener, &SocketAddrUnix::new(&path).unwrap()).unwrap();
  listen(&listener, 0).unwrap();

  let _waiting = UnixStream::connect(&path).unwrap();

  assert_times_out(|| Socket::new(dir.path()).timeout(LIMIT).request("version"));
}

#[test]
fn a_reply_within_the_limit_is_returned() {
  for limit in [TOO_LONG, Duration::MAX] {
    let dir = command_socket(|mut stream| {
      let mut request = [0; 64];
      let length = stream.read(&mut request).unwrap();

      stream.write_all(&request[..length]).unwrap();
    });
    let reply = Socket::new(dir.path()).timeout(limit).request("version");

    assert_eq!(reply.unwrap(), "version");
  }
}

#[test]
fn a_crashed_instance_is_no_instance_with_a_limit_too() {
  let dir = tempfile::tempdir().unwrap();

  drop(UnixListener::bind(dir.path().join(".socket.sock")).unwrap());

  let result = Socket::new(dir.path()).timeout(LIMIT).request("version");

  assert!(
    matches!(result, Err(Error::NoInstance { .. })),
    "{result:?}"
  );
}

#[test]
fn following_events_has_no_limit() {
  let dir = tempfile::tempdir().unwrap();
  let listener = UnixListener::bind(dir.path().join(".socket2.sock")).unwrap();

  thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();

    thread::sleep(LIMIT * 3);
    stream.write_all(b"submap>>resize\n").unwrap();
  });

  let mut events = Socket::new(dir.path()).timeout(LIMIT).events().unwrap();

  assert!(events.next().unwrap().is_ok());
}
