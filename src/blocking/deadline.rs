//! Connecting, reading and writing within a time limit.

use rustix::io::Errno;
use rustix::net::sockopt::{Timeout, set_socket_timeout};
use rustix::net::{AddressFamily, SocketAddrUnix, SocketFlags, SocketType, connect, socket_with};
use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};

/// A connection whose every read and write must finish before one deadline.
/// Past it they fail with [`ErrorKind::TimedOut`].
pub(super) struct DeadlineStream {
  stream: UnixStream,
  deadline: Instant,
}

impl DeadlineStream {
  /// Connects to the socket at `path`, which waits while the listener's queue
  /// is full.
  pub(super) fn connect(path: &Path, deadline: Instant) -> io::Result<Self> {
    let address = SocketAddrUnix::new(path)?;
    let socket = socket_with(
      AddressFamily::UNIX,
      SocketType::STREAM,
      SocketFlags::CLOEXEC,
      None,
    )?;

    loop {
      // unix(7): the send timeout is also how long connecting may block.
      set_socket_timeout(&socket, Timeout::Send, Some(remaining(deadline)?))?;

      match connect(&socket, &address) {
        Err(Errno::INTR) => {}
        Err(err) => return Err(timed_out(err.into())),
        Ok(()) => break,
      }
    }

    Ok(Self {
      stream: socket.into(),
      deadline,
    })
  }
}

impl Read for DeadlineStream {
  fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
    self
      .stream
      .set_read_timeout(Some(remaining(self.deadline)?))?;

    self.stream.read(buf).map_err(timed_out)
  }
}

impl Write for DeadlineStream {
  fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
    self
      .stream
      .set_write_timeout(Some(remaining(self.deadline)?))?;

    self.stream.write(buf).map_err(timed_out)
  }

  fn flush(&mut self) -> io::Result<()> {
    self.stream.flush()
  }
}

/// The time left until `deadline`, or an error if there is none.
fn remaining(deadline: Instant) -> io::Result<Duration> {
  let left = deadline.saturating_duration_since(Instant::now());

  if left.is_zero() {
    return Err(timeout_error());
  }

  Ok(left)
}

/// Turns the `EAGAIN` of a socket timeout into [`ErrorKind::TimedOut`].
fn timed_out(err: io::Error) -> io::Error {
  match err.kind() {
    ErrorKind::WouldBlock => timeout_error(),
    _ => err,
  }
}

/// The error for a request that ran out of time.
fn timeout_error() -> io::Error {
  io::Error::new(ErrorKind::TimedOut, "no complete reply within the timeout")
}
