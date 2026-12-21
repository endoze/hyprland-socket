//! Loaded plugins.

use serde::Deserialize;

/// A loaded plugin, from [`query::Plugins`](crate::query::Plugins). The text
/// fields hold what the plugin says about itself.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct Plugin {
  /// Name of the plugin, which is not its path.
  pub name: String,
  /// Who wrote it.
  #[serde(default)]
  pub author: String,
  /// Hyprland's handle for it, in hexadecimal without `0x`.
  #[serde(default)]
  pub handle: String,
  /// Its version, in any form.
  #[serde(default)]
  pub version: String,
  /// What it does.
  #[serde(default)]
  pub description: String,
}
