//! Reading a socket line by line.

use crate::LineSplitter;
use std::io::{self, ErrorKind, Read};

/// Bytes asked for in one read.
const CHUNK: usize = 8192;

/// Blocking iterator over the lines of `reader`. Yields `Err` only for I/O
/// failures, and ends when the other side closes the connection.
#[derive(Debug)]
pub(super) struct Lines<R> {
  reader: R,
  splitter: LineSplitter,
}

impl<R: Read> Lines<R> {
  /// Reads lines from `reader`, which needs no buffering of its own.
  pub(super) fn new(reader: R) -> Self {
    Self {
      reader,
      splitter: LineSplitter::new(),
    }
  }
}

impl<R: Read> Iterator for Lines<R> {
  type Item = io::Result<String>;

  fn next(&mut self) -> Option<Self::Item> {
    let mut chunk = [0; CHUNK];

    loop {
      if let Some(line) = self.splitter.next_line() {
        return Some(Ok(line));
      }

      match self.reader.read(&mut chunk) {
        Ok(0) => return self.splitter.finish().map(Ok),
        Ok(length) => self.splitter.push(&chunk[..length]),
        Err(err) if err.kind() == ErrorKind::Interrupted => {}
        Err(err) => return Some(Err(err)),
      }
    }
  }
}
