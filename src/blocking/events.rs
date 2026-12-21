//! Following events.

use super::{Socket, lines::Lines};
use crate::{Event, Result};
use std::fmt;
use std::io::{self, Read};
use std::os::unix::net::UnixStream;

impl Socket {
  /// Opens the event stream. Each call is a new subscription, which sees
  /// events from then on. Fails with
  /// [`Error::NoInstance`](crate::Error::NoInstance) if Hyprland has crashed.
  ///
  /// ```no_run
  /// use hyprland_socket::{Event, Socket};
  ///
  /// for event in Socket::from_env()?.events()? {
  ///   if let Event::Workspace(workspace) = event? {
  ///     println!("now on {}", workspace.address);
  ///   }
  /// }
  /// # Ok::<(), hyprland_socket::Error>(())
  /// ```
  pub fn events(&self) -> Result<Events> {
    self.open_events().map(Events::new)
  }
}

/// Blocking iterator over events. Yields `Err` only for I/O failures, and
/// ends when Hyprland closes the socket.
pub struct Events<R = UnixStream> {
  lines: Lines<R>,
}

impl<R: Read> Events<R> {
  /// Reads events from `reader`, one per line. It needs no buffering of its
  /// own.
  pub fn new(reader: R) -> Self {
    Self {
      lines: Lines::new(reader),
    }
  }
}

impl<R: Read> Iterator for Events<R> {
  type Item = io::Result<Event>;

  fn next(&mut self) -> Option<Self::Item> {
    let line = self.lines.next()?;

    Some(line.map(|line| Event::parse(&line)))
  }
}

impl<R> fmt::Debug for Events<R> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Events").finish_non_exhaustive()
  }
}
