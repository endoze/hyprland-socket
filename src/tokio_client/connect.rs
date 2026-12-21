//! Connecting to a socket.

use std::io::{self, ErrorKind};
use std::path::Path;
use std::time::Duration;
use tokio::net::UnixStream;
use tokio::time::sleep;

/// Time between attempts to connect to a socket whose queue is full.
const RETRY_DELAY: Duration = Duration::from_millis(5);

/// Connects to the socket at `path`, waiting for as long as Hyprland has no
/// room for another connection. Any other failure is returned at once.
pub(super) async fn connect(path: &Path) -> io::Result<UnixStream> {
  loop {
    match UnixStream::connect(path).await {
      // connect(2): a non-blocking Unix socket fails with EAGAIN when the
      // listener's queue is full, and nothing reports when there is room.
      Err(err) if err.kind() == ErrorKind::WouldBlock => sleep(RETRY_DELAY).await,
      result => return result,
    }
  }
}
