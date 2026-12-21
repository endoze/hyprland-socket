//! Hyprland's log: the recent part of it, and the lines added from then on.
//!
//! Hyprland's logging is off by default. Unless the user sets
//! `debug:disable_logs` to false, the recent log stops growing early in
//! startup and following it yields nothing.

use crate::{Request, Result};

/// The end of the log, about its last 4096 bytes (`rollinglog`).
///
/// The reply is text and may be empty. Entries are separated by line endings
/// but can also contain them, so a line is not always a whole entry. An entry
/// usually looks like `DEBUG ]: [function] message`, with ` @ ` and the time
/// after the level when `debug:disable_time` is false.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RollingLog;

impl Request for RollingLog {
  type Reply = String;

  fn encode(&self) -> String {
    "rollinglog".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<String> {
    Ok(reply.to_owned())
  }
}

/// The text that asks to follow the log. It is not a [`Request`], because the
/// reply only ends when either side closes the connection. Split the reply
/// with [`LineSplitter`](crate::LineSplitter) and pass each line to
/// [`NewLines::is_new`].
pub const FOLLOW: &str = "f/rollinglog";

/// Tells new log lines from the recent log, which Hyprland sends first when
/// the log is followed.
///
/// Hyprland marks the start of following with a line of its own, joined to
/// the last recent line. An older log message that ends in that exact text
/// cannot be told apart from it, and the recent lines after it would count as
/// new.
///
/// ```
/// use hyprland_socket::log::NewLines;
///
/// let mut lines = NewLines::new();
/// assert!(!lines.is_new("DEBUG ]: [example] old"));
/// assert!(!lines.is_new("DEBUG ]: [example] old[LOG] Following log to socket: 57 started"));
/// assert!(lines.is_new("[example] new"));
/// ```
#[derive(Debug, Clone, Default)]
pub struct NewLines {
  started: bool,
}

impl NewLines {
  /// Starts at the beginning of the reply to [`FOLLOW`].
  pub fn new() -> Self {
    Self::default()
  }

  /// Whether `line` was logged after following started. Expects every line of
  /// the reply, in order and without its line ending.
  pub fn is_new(&mut self, line: &str) -> bool {
    let is_new = self.started;

    self.started = self.started || ends_recent_log(line);

    is_new
  }
}

/// Whether `line` ends in `[LOG] Following log to socket: <number> started`.
fn ends_recent_log(line: &str) -> bool {
  line
    .strip_suffix(" started")
    .and_then(|line| line.rsplit_once("[LOG] Following log to socket: "))
    .is_some_and(|(_, socket)| {
      !socket.is_empty() && socket.bytes().all(|byte| byte.is_ascii_digit())
    })
}
