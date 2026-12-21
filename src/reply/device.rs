//! Input devices.

use serde::Deserialize;

/// The input devices from [`query::Devices`](crate::query::Devices).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct Devices {
  /// Every keyboard Hyprland knows about.
  #[serde(default)]
  pub keyboards: Vec<Keyboard>,
}

/// A keyboard.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct Keyboard {
  /// Device name, as accepted by
  /// [`SwitchXkbLayout`](crate::command::SwitchXkbLayout).
  pub name: String,
  /// Human-readable name of the active layout, such as `English (US)`.
  pub active_keymap: String,
  /// Whether this is the main keyboard.
  #[serde(default)]
  pub main: bool,
}
