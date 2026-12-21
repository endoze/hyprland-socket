//! The dispatch command, which runs a dispatcher.

use crate::Result;
use crate::request::{Request, decode_ok};

/// Runs a dispatcher (`dispatch`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispatch {
  dispatcher: String,
}

impl Dispatch {
  /// Runs `dispatcher` as written. Hyprland 0.57 takes a Lua expression such
  /// as `hl.dsp.focus({ workspace = "2" })`, and older versions take text
  /// such as `workspace 2`.
  pub fn raw(dispatcher: impl Into<String>) -> Self {
    Self {
      dispatcher: dispatcher.into(),
    }
  }
}

impl Request for Dispatch {
  type Reply = ();

  fn encode(&self) -> String {
    format!("dispatch {}", self.dispatcher)
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}
