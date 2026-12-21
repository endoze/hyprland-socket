//! A fake Hyprland, and the opt-in route to a real one. Client-agnostic: both
//! only name the directory holding an instance's sockets.

use hyprland_socket::Instance;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::thread;
use tempfile::TempDir;

/// Set this environment variable to also run the shared tests against a
/// running Hyprland.
const LIVE: &str = "HYPRLAND_SOCKET_LIVE";

/// Signature of the fake instance, in Hyprland's `commit_time_random` form.
pub const SIGNATURE: &str = "0123456789abcdef_1700000000_42";

/// What Hyprland answers when it does not know a request.
const UNKNOWN_REQUEST: &[u8] = b"unknown request";

/// Bytes written to the event socket at a time, so that lines arrive split.
const EVENT_CHUNK: usize = 7;

/// A runtime directory holding one instance, whose command socket replays
/// fixture replies and whose event socket streams fixture lines and closes.
pub struct FakeHyprland {
  root: TempDir,
}

impl FakeHyprland {
  /// Starts an instance that answers every query with its fixture.
  pub fn start() -> Self {
    Self::with_replies([])
  }

  /// Starts an instance that also answers each given request with the paired
  /// bytes, in place of a fixture if there is one.
  pub fn with_replies<const N: usize>(extra: [(&str, &[u8]); N]) -> Self {
    let mut replies = fixture_replies();
    for (request, reply) in extra {
      replies.insert(request.to_owned(), reply.to_vec());
    }

    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join(SIGNATURE);
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(
      dir.join("hyprland.lock"),
      format!("{}\nwayland-9\n", std::process::id()),
    )
    .unwrap();

    let commands = UnixListener::bind(dir.join(".socket.sock")).unwrap();
    thread::spawn(move || answer_requests(&commands, &replies));

    let events = UnixListener::bind(dir.join(".socket2.sock")).unwrap();
    thread::spawn(move || stream_events(&events));

    Self { root }
  }

  /// The directory that holds instance directories.
  pub fn root(&self) -> &Path {
    self.root.path()
  }

  /// The directory holding this instance's sockets.
  pub fn dir(&self) -> PathBuf {
    self.root.path().join(SIGNATURE)
  }
}

/// The socket directory of a running Hyprland, or `None` unless [`LIVE`] is
/// set. Uses `HYPRLAND_INSTANCE_SIGNATURE` if set, else the newest instance.
pub fn live_dir() -> Option<PathBuf> {
  if std::env::var_os(LIVE).is_none() {
    eprintln!("skipped: set {LIVE}=1 to run against a real Hyprland");
    return None;
  }

  let wanted = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok();
  let instance = Instance::list()
    .unwrap()
    .into_iter()
    .rfind(|i| wanted.as_ref().is_none_or(|wanted| *wanted == i.signature))
    .expect("no running Hyprland");

  Some(instance.dir().to_owned())
}

/// Replies replayed by default, by request text.
fn fixture_replies() -> HashMap<String, Vec<u8>> {
  let queries = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/queries");

  std::fs::read_dir(queries)
    .unwrap()
    .map(|entry| entry.unwrap().path())
    .map(|path| {
      let query = path.file_stem().unwrap().to_str().unwrap();
      (format!("j/{query}"), std::fs::read(&path).unwrap())
    })
    .collect()
}

/// Answers one request per connection, for as long as the test runs.
fn answer_requests(listener: &UnixListener, replies: &HashMap<String, Vec<u8>>) {
  for stream in listener.incoming() {
    let mut stream = stream.unwrap();
    let mut request = vec![0; 8192];
    let length = stream.read(&mut request).unwrap();
    let request = String::from_utf8_lossy(&request[..length]);

    let reply = replies
      .get(request.as_ref())
      .map_or(UNKNOWN_REQUEST, Vec::as_slice);
    stream.write_all(reply).unwrap();
  }
}

/// Sends the event fixture to each subscriber, then closes the connection.
fn stream_events(listener: &UnixListener) {
  let session = include_bytes!("../fixtures/events/session.txt");

  for stream in listener.incoming() {
    let mut stream = stream.unwrap();
    for chunk in session.chunks(EVENT_CHUNK) {
      if stream.write_all(chunk).is_err() {
        break;
      }
    }
  }
}
