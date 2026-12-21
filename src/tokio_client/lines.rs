//! Reading a socket line by line.

use crate::LineSplitter;
use futures_core::Stream;
use std::io::{self, ErrorKind};
use std::pin::Pin;
use std::task::{Context, Poll, ready};
use tokio::io::{AsyncRead, ReadBuf};

/// Bytes asked for in one read.
const CHUNK: usize = 8192;

/// Stream of the lines of `reader`. Yields `Err` only for I/O failures, and
/// ends when the other side closes the connection. Bytes of an unfinished line
/// stay here, so dropping a wait for the next line loses nothing.
#[derive(Debug)]
pub(super) struct Lines<R> {
  reader: R,
  splitter: LineSplitter,
}

impl<R: AsyncRead + Unpin> Lines<R> {
  /// Reads lines from `reader`, which needs no buffering of its own.
  pub(super) fn new(reader: R) -> Self {
    Self {
      reader,
      splitter: LineSplitter::new(),
    }
  }
}

impl<R: AsyncRead + Unpin> Stream for Lines<R> {
  type Item = io::Result<String>;

  fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
    let mut chunk = [0; CHUNK];

    loop {
      if let Some(line) = self.splitter.next_line() {
        return Poll::Ready(Some(Ok(line)));
      }

      let mut read = ReadBuf::new(&mut chunk);

      match ready!(Pin::new(&mut self.reader).poll_read(context, &mut read)) {
        Ok(()) if read.filled().is_empty() => {
          return Poll::Ready(self.splitter.finish().map(Ok));
        }
        Ok(()) => self.splitter.push(read.filled()),
        Err(err) if err.kind() == ErrorKind::Interrupted => {}
        Err(err) => return Poll::Ready(Some(Err(err))),
      }
    }
  }
}
