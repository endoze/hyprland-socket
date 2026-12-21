//! Reading and following the log.

use super::{Socket, lines::Lines};
use crate::Result;
use crate::log::{FOLLOW, NewLines, RollingLog};
use std::fmt;
use std::io::{self, Read};
use std::os::unix::net::UnixStream;

impl Socket {
  /// Returns the end of Hyprland's log, about its last 4096 bytes.
  ///
  /// Hyprland's logging is off by default. Unless the user sets
  /// `debug:disable_logs` to false, this is at most what was logged early in
  /// startup.
  pub fn recent_log(&self) -> Result<String> {
    self.send(&RollingLog)
  }

  /// Follows Hyprland's log from now on. Dropping the result closes the
  /// connection. Fails with [`Error::NoInstance`](crate::Error::NoInstance) if
  /// Hyprland has crashed.
  ///
  /// Hyprland's logging is off by default. Unless the user sets
  /// `debug:disable_logs` to false, no line ever arrives, and reading the
  /// next one blocks until Hyprland exits.
  ///
  /// ```no_run
  /// use hyprland_socket::Socket;
  ///
  /// for line in Socket::from_env()?.follow_log()? {
  ///   println!("{}", line?);
  /// }
  /// # Ok::<(), hyprland_socket::Error>(())
  /// ```
  pub fn follow_log(&self) -> Result<LogLines> {
    self.open_request(FOLLOW).map(LogLines::new)
  }
}

/// Blocking iterator over new log lines. Yields `Err` only for I/O failures,
/// and ends when Hyprland closes the connection.
///
/// Lines look like `[function] message`, without the level and time that
/// [`Socket::recent_log`] shows. A message that contains line endings arrives
/// as several lines, which cannot be told apart from separate messages.
///
/// The recent log Hyprland sends first is skipped, as described at
/// [`NewLines`]. Lines logged in the moment before Hyprland starts following
/// are not sent.
///
/// Hyprland also closes the connection when more than 64 KiB is waiting to be
/// read, which looks the same as Hyprland exiting. The last line may then be
/// cut short.
pub struct LogLines<R = UnixStream> {
  lines: Lines<R>,
  new_lines: NewLines,
}

impl<R: Read> LogLines<R> {
  /// Reads the reply to [`FOLLOW`] from `reader`, which needs no buffering of
  /// its own.
  pub fn new(reader: R) -> Self {
    Self {
      lines: Lines::new(reader),
      new_lines: NewLines::new(),
    }
  }
}

impl<R: Read> Iterator for LogLines<R> {
  type Item = io::Result<String>;

  fn next(&mut self) -> Option<Self::Item> {
    self.lines.find(|line| {
      line
        .as_ref()
        .map_or(true, |line| self.new_lines.is_new(line))
    })
  }
}

impl<R> fmt::Debug for LogLines<R> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("LogLines").finish_non_exhaustive()
  }
}
