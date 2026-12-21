//! Following events.

use super::{AsyncSocket, lines::Lines};
use crate::{Event, Result};
use futures_core::Stream;
use std::pin::Pin;
use std::task::{Context, Poll, ready};
use std::{fmt, io};
use tokio::io::AsyncRead;
use tokio::net::UnixStream;

impl AsyncSocket {
  /// Opens the event stream. Each call is a new subscription, which sees
  /// events from then on. Fails with
  /// [`Error::NoInstance`](crate::Error::NoInstance) if Hyprland has crashed.
  ///
  /// ```no_run
  /// use futures_util::StreamExt;
  /// use hyprland_socket::{AsyncSocket, Event};
  ///
  /// # async fn example() -> hyprland_socket::Result<()> {
  /// let mut events = AsyncSocket::from_env()?.events().await?;
  ///
  /// while let Some(event) = events.next().await {
  ///   if let Event::Workspace(workspace) = event? {
  ///     println!("now on {}", workspace.address);
  ///   }
  /// }
  /// # Ok(())
  /// # }
  /// ```
  pub async fn events(&self) -> Result<EventStream> {
    self.open_events().await.map(EventStream::new)
  }
}

/// Stream of events. Yields `Err` only for I/O failures, and ends when
/// Hyprland closes the socket. Dropping it closes the connection.
///
/// Waiting for the next event is cancel-safe: in a `select!`, an event that
/// has only partly arrived when another branch wins is not lost.
#[must_use = "streams do nothing unless polled"]
pub struct EventStream<R = UnixStream> {
  lines: Lines<R>,
}

impl<R: AsyncRead + Unpin> EventStream<R> {
  /// Reads events from `reader`, one per line. It needs no buffering of its
  /// own.
  pub fn new(reader: R) -> Self {
    Self {
      lines: Lines::new(reader),
    }
  }
}

impl<R: AsyncRead + Unpin> Stream for EventStream<R> {
  type Item = io::Result<Event>;

  fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
    let line = ready!(Pin::new(&mut self.lines).poll_next(context));

    Poll::Ready(line.map(|line| line.map(|line| Event::parse(&line))))
  }
}

impl<R> fmt::Debug for EventStream<R> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("EventStream").finish_non_exhaustive()
  }
}
