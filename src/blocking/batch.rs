//! Sending batches.

use super::Socket;
use crate::{Batch, RequestList, Result};

impl Socket {
  /// Sends several requests as one [`Batch`] and returns each one's own
  /// result, in the same order.
  ///
  /// Fails as a whole on an I/O error, and when a request cannot be batched
  /// or the replies cannot be told apart, as [`Batch`] explains.
  ///
  /// ```no_run
  /// use hyprland_socket::{Socket, query};
  ///
  /// let (workspaces, monitors) =
  ///   Socket::from_env()?.batch((query::Workspaces, query::Monitors))?;
  /// println!("{} workspaces on {} monitors", workspaces?.len(), monitors?.len());
  /// # Ok::<(), hyprland_socket::Error>(())
  /// ```
  pub fn batch<L: RequestList>(&self, requests: L) -> Result<L::Replies> {
    self.send(&Batch::new(requests)?)
  }
}
