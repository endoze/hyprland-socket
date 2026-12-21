//! One method per command.

use super::Socket;
use crate::{Result, command};

impl Socket {
  /// Switches `device`'s keyboard layout. `layout` is `next`, `prev`, or a
  /// layout index.
  pub fn switch_xkb_layout(&self, device: &str, layout: &str) -> Result<()> {
    self.send(&command::SwitchXkbLayout::new(device, layout))
  }
}
