//! Running dispatchers.

use super::Socket;
use crate::{Result, dispatch::Dispatch};

impl Socket {
  /// Runs a dispatcher as written. Hyprland 0.57 takes a Lua expression such
  /// as `hl.dsp.focus({ workspace = "2" })`, and older versions take text
  /// such as `workspace 2`.
  pub fn dispatch(&self, dispatcher: &str) -> Result<()> {
    self.send(&Dispatch::raw(dispatcher))
  }
}
