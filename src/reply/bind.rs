//! Key bindings and global shortcuts.

use super::wire;
use serde::Deserialize;

/// A key binding from [`Binds`](crate::query::Binds).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct Bind {
  /// Whether it also works while the session is locked.
  #[serde(default)]
  pub locked: bool,
  /// Whether it is a mouse binding, held while the pointer moves.
  #[serde(default)]
  pub mouse: bool,
  /// Whether it runs when the key is released.
  #[serde(default)]
  pub release: bool,
  /// Whether it repeats while the key is held.
  #[serde(default)]
  pub repeat: bool,
  /// Whether it runs once the key has been held for a while.
  #[serde(default, rename = "longPress")]
  pub long_press: bool,
  /// Whether the focused window also gets the key.
  #[serde(default)]
  pub non_consuming: bool,
  /// Whether the focused window gets the key only if the binding does
  /// nothing.
  #[serde(default)]
  pub auto_consuming: bool,
  /// Modifiers as a sum of Shift 1, Caps Lock 2, Ctrl 4, Alt 8, Mod2 16,
  /// Mod3 32, Super 64 and Mod5 128.
  #[serde(default)]
  pub modmask: u32,
  /// Submap it belongs to, or empty for the default one.
  #[serde(default)]
  pub submap: String,
  /// Whether it works in every submap.
  #[serde(default, deserialize_with = "wire::quoted_bool")]
  pub submap_universal: bool,
  /// Key name, such as `Q` or `mouse:272`. Empty for a binding by key code or
  /// to any key.
  #[serde(default)]
  pub key: String,
  /// Key code, or 0 for a binding by name.
  #[serde(default)]
  pub keycode: i64,
  /// Whether any key triggers it.
  #[serde(default)]
  pub catch_all: bool,
  /// Description from the config. Absent if there is none or it is empty.
  #[serde(default, deserialize_with = "wire::non_empty")]
  pub description: Option<String>,
  /// Whether it works while an application captures the input.
  #[serde(default)]
  pub allow_input_capture: bool,
  /// What it runs, such as `HL.Dispatcher(focus)` under a Lua config.
  #[serde(default)]
  pub dispatcher: String,
  /// Argument to the dispatcher. Under a Lua config this is an internal
  /// reference number.
  #[serde(default)]
  pub arg: String,
}

/// A shortcut an application registered, from
/// [`GlobalShortcuts`](crate::query::GlobalShortcuts).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct GlobalShortcut {
  /// Application ID and shortcut ID, joined by a colon.
  pub name: String,
  /// What the application says it does.
  #[serde(default)]
  pub description: String,
  /// Application ID. Only sent for a shortcut whose trigger the application
  /// chose.
  pub app_id: Option<String>,
  /// The keys that trigger it. Sent along with [`Self::app_id`].
  pub trigger: Option<String>,
}
