//! Compositor status.

use serde::Deserialize;
use std::fmt;

/// Compositor status from [`query::Status`](crate::query::Status).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Status {
  /// Config provider in use. Compares with a string too:
  /// `status.config_provider == "lua"`.
  pub config_provider: ConfigProvider,
  /// What Hyprland draws to: `drm`, `wayland` when nested in another
  /// compositor, or `error` when it has neither.
  #[serde(default)]
  pub backend: String,
}

/// The language the instance's configuration is written in. Only a Lua
/// provider accepts dispatchers.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize)]
#[serde(from = "String")]
#[non_exhaustive]
pub enum ConfigProvider {
  /// Lua, sent as `lua`.
  Lua,
  /// The legacy format, as `hyprlang`. Hyprland 0.57.0 supports only Lua and
  /// never sends this.
  Hyprlang,
  /// Anything else, by the name Hyprland sent.
  Other(String),
}

impl ConfigProvider {
  /// The name Hyprland uses.
  pub fn as_str(&self) -> &str {
    match self {
      Self::Lua => "lua",
      Self::Hyprlang => "hyprlang",
      Self::Other(name) => name,
    }
  }
}

impl From<String> for ConfigProvider {
  fn from(name: String) -> Self {
    match name.as_str() {
      "lua" => Self::Lua,
      "hyprlang" => Self::Hyprlang,
      _ => Self::Other(name),
    }
  }
}

impl PartialEq<str> for ConfigProvider {
  fn eq(&self, other: &str) -> bool {
    self.as_str() == other
  }
}

impl PartialEq<&str> for ConfigProvider {
  fn eq(&self, other: &&str) -> bool {
    self.as_str() == *other
  }
}

impl fmt::Display for ConfigProvider {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.as_str())
  }
}
