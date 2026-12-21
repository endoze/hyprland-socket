//! Sending batches.

use super::AsyncSocket;
use crate::{Batch, RequestList, Result};

impl AsyncSocket {
  /// Sends several requests as one [`Batch`] and returns each one's own
  /// result, in the same order.
  ///
  /// Fails as a whole on an I/O error, and when a request cannot be batched
  /// or the replies cannot be told apart, as [`Batch`] explains.
  ///
  /// ```no_run
  /// use hyprland_socket::{AsyncSocket, query};
  ///
  /// # async fn example() -> hyprland_socket::Result<()> {
  /// let socket = AsyncSocket::from_env()?;
  /// let (workspaces, monitors) =
  ///   socket.batch((query::Workspaces, query::Monitors)).await?;
  /// println!("{} workspaces on {} monitors", workspaces?.len(), monitors?.len());
  /// # Ok(())
  /// # }
  /// ```
  pub async fn batch<L: RequestList>(&self, requests: L) -> Result<L::Replies> {
    self.send(&Batch::new(requests)?).await
  }
}
