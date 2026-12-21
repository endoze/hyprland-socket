//! Workspace rules.

use super::{Edges, wire};
use serde::Deserialize;

/// A rule for workspaces from [`WorkspaceRules`](crate::query::WorkspaceRules).
/// A setting the rule leaves alone is `None`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct WorkspaceRule {
  /// Which workspaces the rule covers, as written in the config, such as `2`,
  /// `name:code` or `special:chat`.
  #[serde(rename = "workspaceString")]
  pub selector: String,
  /// Whether the rule applies. Older Hyprland versions list only rules that
  /// do.
  #[serde(default = "enabled")]
  pub enabled: bool,
  /// Monitor the workspace opens on: a name, or `desc:` and a description.
  pub monitor: Option<String>,
  /// Whether this is the monitor's first workspace.
  pub default: Option<bool>,
  /// Whether the workspace is kept while empty.
  pub persistent: Option<bool>,
  /// Gaps between windows.
  #[serde(default, deserialize_with = "wire::gaps")]
  pub gaps_in: Option<Edges>,
  /// Gaps between windows and the monitor's edges.
  #[serde(default, deserialize_with = "wire::gaps")]
  pub gaps_out: Option<Edges>,
  /// Border width.
  pub border_size: Option<i64>,
  /// Whether windows have borders.
  pub border: Option<bool>,
  /// Whether windows have rounded corners.
  pub rounding: Option<bool>,
  /// Whether windows have decorations.
  pub decorate: Option<bool>,
  /// Whether windows have shadows.
  pub shadow: Option<bool>,
  /// Display name the workspace starts with.
  pub default_name: Option<String>,
  /// Command run when the workspace is created empty.
  pub on_created_empty: Option<String>,
}

/// State of a rule that does not report one.
fn enabled() -> bool {
  true
}
