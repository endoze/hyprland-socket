//! Commands: requests that change the instance and answer only with success
//! or a reason for failure. The dispatch command is in [`crate::dispatch`].

use crate::Result;
use crate::request::{Request, decode_ok};

/// Switches a keyboard's layout (`switchxkblayout`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchXkbLayout {
  device: String,
  layout: String,
}

impl SwitchXkbLayout {
  /// Switches `device`, a [`Keyboard::name`](crate::Keyboard::name), to
  /// `layout`, which is `next`, `prev`, or a layout index.
  pub fn new(device: impl Into<String>, layout: impl Into<String>) -> Self {
    Self {
      device: device.into(),
      layout: layout.into(),
    }
  }
}

impl Request for SwitchXkbLayout {
  type Reply = ();

  fn encode(&self) -> String {
    format!("switchxkblayout {} {}", self.device, self.layout)
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}
