//! Following the log.

use super::{AsyncSocket, lines::Lines};
use crate::Result;
use crate::log::{FOLLOW, NewLines};
use futures_core::Stream;
use std::pin::Pin;
use std::task::{Context, Poll, ready};
use std::{fmt, io};
use tokio::io::AsyncRead;
use tokio::net::UnixStream;

impl AsyncSocket {
  /// Follows Hyprland's log from now on. Dropping the result closes the
  /// connection. Fails with [`Error::NoInstance`](crate::Error::NoInstance) if
  /// Hyprland has crashed.
  ///
  /// Hyprland's logging is off by default. Unless the user sets
  /// `debug:disable_logs` to false, no line ever arrives, and the stream stays
  /// pending until Hyprland exits.
  ///
  /// ```no_run
  /// use futures_util::StreamExt;
  /// use hyprland_socket::AsyncSocket;
  ///
  /// # async fn example() -> hyprland_socket::Result<()> {
  /// let mut lines = AsyncSocket::from_env()?.follow_log().await?;
  ///
  /// while let Some(line) = lines.next().await {
  ///   println!("{}", line?);
  /// }
  /// # Ok(())
  /// # }
  /// ```
  pub async fn follow_log(&self) -> Result<LogStream> {
    self.open_request(FOLLOW).await.map(LogStream::new)
  }
}

/// Stream of new log lines. Yields `Err` only for I/O failures, and ends when
/// Hyprland closes the connection. Dropping it closes the connection.
///
/// Waiting for the next line is cancel-safe: in a `select!`, a line that has
/// only partly arrived when another branch wins is not lost.
///
/// Lines look like `[function] message`, without the level and time that
/// [`AsyncSocket::recent_log`] shows. A message that contains line endings
/// arrives as several lines, which cannot be told apart from separate
/// messages.
///
/// The recent log Hyprland sends first is skipped, as described at
/// [`NewLines`]. Lines logged in the moment before Hyprland starts following
/// are not sent.
///
/// Hyprland also closes the connection when more than 64 KiB is waiting to be
/// read, which looks the same as Hyprland exiting. The last line may then be
/// cut short.
#[must_use = "streams do nothing unless polled"]
pub struct LogStream<R = UnixStream> {
  lines: Lines<R>,
  new_lines: NewLines,
}

impl<R: AsyncRead + Unpin> LogStream<R> {
  /// Reads the reply to [`FOLLOW`] from `reader`, which needs no buffering of
  /// its own.
  pub fn new(reader: R) -> Self {
    Self {
      lines: Lines::new(reader),
      new_lines: NewLines::new(),
    }
  }
}

impl<R: AsyncRead + Unpin> Stream for LogStream<R> {
  type Item = io::Result<String>;

  fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
    loop {
      match ready!(Pin::new(&mut self.lines).poll_next(context)) {
        Some(Ok(line)) if !self.new_lines.is_new(&line) => {}
        line => return Poll::Ready(line),
      }
    }
  }
}

impl<R> fmt::Debug for LogStream<R> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("LogStream").finish_non_exhaustive()
  }
}
