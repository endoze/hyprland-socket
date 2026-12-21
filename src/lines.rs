//! Splitting the bytes of a socket stream into lines.

/// Collects bytes as they are read and hands them back as lines.
///
/// Reading is left to the caller, so any client can use it. Invalid UTF-8,
/// which window titles can contain, is replaced rather than refused.
///
/// ```
/// use hyprland_socket::LineSplitter;
///
/// let mut lines = LineSplitter::new();
/// lines.push(b"submap>>resize\nsub");
/// assert_eq!(lines.next_line().as_deref(), Some("submap>>resize"));
/// assert_eq!(lines.next_line(), None);
/// ```
#[derive(Debug, Clone, Default)]
pub struct LineSplitter {
  buffer: Vec<u8>,
  /// Bytes of `buffer` already returned as lines.
  consumed: usize,
  /// Bytes of `buffer` known to hold no further line ending.
  searched: usize,
}

impl LineSplitter {
  /// Starts with nothing buffered.
  pub fn new() -> Self {
    Self::default()
  }

  /// Adds bytes as read from the stream, in any chunk size.
  pub fn push(&mut self, bytes: &[u8]) {
    self.buffer.drain(..self.consumed);

    self.searched -= self.consumed;
    self.consumed = 0;

    self.buffer.extend_from_slice(bytes);
  }

  /// Returns the next complete line without its line ending, or `None` until
  /// more bytes are pushed.
  pub fn next_line(&mut self) -> Option<String> {
    let Some(length) = self.buffer[self.searched..]
      .iter()
      .position(|&byte| byte == b'\n')
    else {
      self.searched = self.buffer.len();

      return None;
    };

    let end = self.searched + length;
    let line = String::from_utf8_lossy(&self.buffer[self.consumed..end]).into_owned();
    self.consumed = end + 1;
    self.searched = self.consumed;

    Some(line)
  }

  /// Returns what follows the last line ending, if anything. Call it once
  /// the stream has ended and [`Self::next_line`] returns `None`.
  pub fn finish(&mut self) -> Option<String> {
    let rest = String::from_utf8_lossy(&self.buffer[self.consumed..]).into_owned();
    *self = Self::default();

    (!rest.is_empty()).then_some(rest)
  }
}
