//! Workspaces, and references to them from other replies.

use serde::Deserialize;

/// A workspace as listed by [`Workspaces`](crate::query::Workspaces) and
/// [`ActiveWorkspace`](crate::query::ActiveWorkspace).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "RawWorkspace")]
#[non_exhaustive]
pub struct Workspace {
  /// The workspace's identity, matching the address in workspace events.
  pub address: String,
  /// Workspace ID. Hyprland 0.57 and later omit it for special and named
  /// workspaces.
  pub id: Option<i64>,
  /// Whether this is a special workspace.
  pub kind: WorkspaceKind,
  /// Display name, such as `2` or `special:scratch`.
  pub name: String,
  /// Name of the monitor showing this workspace, or `?` if it has none.
  pub monitor: String,
  /// ID of the monitor showing this workspace, if it has one.
  pub monitor_id: Option<i64>,
  /// Number of windows on the workspace.
  pub windows: u32,
  /// Whether a window on the workspace is fullscreen.
  pub has_fullscreen: bool,
  /// Address of the last focused window, such as `0x55d1c0a8e0f0`, or `0x0`
  /// if there is none.
  pub last_window: String,
  /// Title of the last focused window.
  pub last_window_title: String,
  /// Whether the workspace is kept while empty.
  pub is_persistent: bool,
  /// Layout of its tiled windows: `dwindle`, `master`, `scrolling`,
  /// `monocle`, one added by a plugin or the config, or `unknown`.
  pub tiled_layout: String,
}

impl Workspace {
  /// Whether this is a special workspace.
  pub fn is_special(&self) -> bool {
    self.kind == WorkspaceKind::Special
  }
}

/// A short reference to a workspace, as nested in monitor and client replies.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "RawWorkspaceRef")]
#[non_exhaustive]
pub struct WorkspaceRef {
  /// The workspace's identity, matching the address in workspace events.
  pub address: String,
  /// Workspace ID, absent for special and named workspaces on Hyprland
  /// 0.57 and later.
  pub id: Option<i64>,
  /// Whether this is a special workspace.
  pub kind: WorkspaceKind,
  /// Display name.
  pub name: String,
}

/// The two kinds of workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WorkspaceKind {
  /// Shown by a monitor as its current workspace.
  Normal,
  /// Shown over a monitor's current workspace.
  Special,
}

impl WorkspaceKind {
  /// Reads the `type` Hyprland sends. Versions before 0.57 send none, and
  /// always name special workspaces with a `special:` prefix.
  fn new(kind: Option<&str>, name: &str) -> Self {
    let special = match kind {
      Some(kind) => kind == "special",
      None => name.starts_with("special:"),
    };

    if special { Self::Special } else { Self::Normal }
  }
}

/// Resolves a workspace's address. A reply with only an ID uses that number,
/// which is what events from the same Hyprland version carry.
fn address(address: Option<String>, id: Option<i64>, name: &str) -> String {
  address
    .or_else(|| id.map(|id| id.to_string()))
    .unwrap_or_else(|| name.to_owned())
}

/// Wire shape of [`Workspace`].
#[derive(Deserialize)]
struct RawWorkspace {
  address: Option<String>,
  id: Option<i64>,
  #[serde(rename = "type")]
  kind: Option<String>,
  name: String,
  #[serde(default)]
  monitor: String,
  #[serde(rename = "monitorID")]
  monitor_id: Option<i64>,
  #[serde(default)]
  windows: u32,
  #[serde(default, rename = "hasfullscreen")]
  has_fullscreen: bool,
  #[serde(default, rename = "lastwindow")]
  last_window: String,
  #[serde(default, rename = "lastwindowtitle")]
  last_window_title: String,
  #[serde(default, rename = "ispersistent")]
  is_persistent: bool,
  #[serde(default, rename = "tiledLayout")]
  tiled_layout: String,
}

impl From<RawWorkspace> for Workspace {
  fn from(raw: RawWorkspace) -> Self {
    Self {
      address: address(raw.address, raw.id, &raw.name),
      id: raw.id,
      kind: WorkspaceKind::new(raw.kind.as_deref(), &raw.name),
      name: raw.name,
      monitor: raw.monitor,
      monitor_id: raw.monitor_id,
      windows: raw.windows,
      has_fullscreen: raw.has_fullscreen,
      last_window: raw.last_window,
      last_window_title: raw.last_window_title,
      is_persistent: raw.is_persistent,
      tiled_layout: raw.tiled_layout,
    }
  }
}

/// Wire shape of [`WorkspaceRef`].
#[derive(Deserialize)]
struct RawWorkspaceRef {
  address: Option<String>,
  id: Option<i64>,
  #[serde(rename = "type")]
  kind: Option<String>,
  #[serde(default)]
  name: String,
}

impl From<RawWorkspaceRef> for WorkspaceRef {
  fn from(raw: RawWorkspaceRef) -> Self {
    Self {
      address: address(raw.address, raw.id, &raw.name),
      id: raw.id,
      kind: WorkspaceKind::new(raw.kind.as_deref(), &raw.name),
      name: raw.name,
    }
  }
}
