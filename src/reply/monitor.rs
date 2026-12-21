//! Monitors.

use super::WorkspaceRef;
use serde::{Deserialize, Deserializer};

/// A monitor as listed by [`Monitors`](crate::query::Monitors).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Monitor {
  /// Hyprland's numeric monitor ID.
  pub id: i64,
  /// Connector name, such as `DP-1`.
  pub name: String,
  /// Whether this monitor has focus.
  #[serde(default)]
  pub focused: bool,
  /// The workspace the monitor shows.
  pub active_workspace: WorkspaceRef,
  /// The special workspace open over it, if any.
  #[serde(default, deserialize_with = "open_workspace")]
  pub special_workspace: Option<WorkspaceRef>,
}

/// Reads a workspace reference that Hyprland sends with an empty name when
/// there is no workspace to refer to.
fn open_workspace<'de, D: Deserializer<'de>>(
  deserializer: D,
) -> Result<Option<WorkspaceRef>, D::Error> {
  let workspace = Option::<WorkspaceRef>::deserialize(deserializer)?;
  Ok(workspace.filter(|w| !w.name.is_empty()))
}
