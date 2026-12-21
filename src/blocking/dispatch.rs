//! Running dispatchers.

use super::Socket;
use crate::{Result, dispatch::Dispatch};

impl Socket {
  /// Runs a dispatcher, either a typed one from
  /// [`dispatch`](crate::dispatch) or text, which is sent as written (see
  /// [`Dispatch::raw`]).
  ///
  /// Returns [`Error::Rejected`](crate::Error::Rejected) with Hyprland's
  /// message if it refuses, as it does with
  /// `current config provider doesn't support dispatch` when the config is not
  /// written in Lua. `Ok` does not prove that the window acted on existed.
  ///
  /// ```no_run
  /// use hyprland_socket::Socket;
  /// use hyprland_socket::dispatch::{FocusWorkspace, WorkspaceSelector};
  ///
  /// let socket = Socket::from_env()?;
  /// socket.dispatch(FocusWorkspace::new(WorkspaceSelector::address("2")))?;
  /// socket.dispatch(r#"hl.dsp.focus({ workspace = "2" })"#)?;
  /// # Ok::<(), hyprland_socket::Error>(())
  /// ```
  pub fn dispatch(&self, dispatcher: impl Into<Dispatch>) -> Result<()> {
    self.send(&dispatcher.into())
  }
}
