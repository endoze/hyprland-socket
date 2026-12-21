//! Windows.

use super::{WorkspaceRef, wire};
use serde::{Deserialize, Deserializer};

/// A window as listed by [`Clients`](crate::query::Clients) and
/// [`ActiveWindow`](crate::query::ActiveWindow).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Client {
  /// Window address in `0x` hex form, as in window events.
  pub address: String,
  /// Whether the window is mapped.
  #[serde(default)]
  pub mapped: bool,
  /// Whether the window is hidden, such as behind another in its group.
  #[serde(default)]
  pub hidden: bool,
  /// Whether the window is mapped, accepts input and is not fully
  /// transparent.
  #[serde(default)]
  pub visible: bool,
  /// Whether the window accepts input.
  #[serde(default)]
  pub accepts_input: bool,
  /// Position of the top left corner as `[x, y]`, in layout coordinates.
  /// During an animation this is where the window will end up.
  #[serde(default)]
  pub at: [i32; 2],
  /// Size as `[width, height]`. During an animation this is the final size.
  #[serde(default)]
  pub size: [i32; 2],
  /// The workspace holding the window. Its name is empty if there is none.
  pub workspace: WorkspaceRef,
  /// Whether the window floats rather than being tiled.
  #[serde(default)]
  pub floating: bool,
  /// ID of the monitor the window is on, if any.
  #[serde(default, deserialize_with = "wire::index")]
  pub monitor: Option<i64>,
  /// Window class (Wayland app ID).
  #[serde(default)]
  pub class: String,
  /// Window title.
  #[serde(default)]
  pub title: String,
  /// Class the window opened with.
  #[serde(default)]
  pub initial_class: String,
  /// Title the window opened with.
  #[serde(default)]
  pub initial_title: String,
  /// Owning process ID, or -1 when unknown.
  #[serde(default)]
  pub pid: i64,
  /// Whether this is an X11 window.
  #[serde(default)]
  pub xwayland: bool,
  /// Whether the window is shown on every workspace of its monitor.
  #[serde(default)]
  pub pinned: bool,
  /// Whether the window was pinned before it went fullscreen.
  #[serde(default)]
  pub pin_fullscreened: bool,
  /// How Hyprland shows the window.
  #[serde(flatten, deserialize_with = "fullscreen")]
  pub fullscreen: FullscreenMode,
  /// The mode the application was told it is in, which can differ.
  #[serde(default)]
  pub fullscreen_client: FullscreenMode,
  /// What manages the fullscreen state: `default`, `scrolling` or `unknown`.
  #[serde(default)]
  pub fullscreen_handler: String,
  /// Whether the window may be shown over a fullscreen one.
  #[serde(default)]
  pub allowed_over_fullscreen: bool,
  /// Addresses of every window in this one's group, in order and including
  /// this one. Empty when it is not grouped.
  #[serde(default)]
  pub grouped: Vec<String>,
  /// Tags. Those added by a rule end in `*`.
  #[serde(default)]
  pub tags: Vec<String>,
  /// Address of the window this one has swallowed, if any.
  #[serde(default, deserialize_with = "wire::window")]
  pub swallowing: Option<String>,
  /// Place in the focus history, where 0 is the most recent. Absent for a
  /// window that never had focus.
  #[serde(default, rename = "focusHistoryID", deserialize_with = "wire::index")]
  pub focus_history_id: Option<i64>,
  /// Whether the window keeps the session from going idle.
  #[serde(default)]
  pub inhibiting_idle: bool,
  /// Tag set by the application through `xdg-toplevel-tag`, or empty.
  #[serde(default)]
  pub xdg_tag: String,
  /// Description set along with [`Self::xdg_tag`], or empty.
  #[serde(default)]
  pub xdg_description: String,
  /// Kind of content: `none`, `photo`, `video` or `game`.
  #[serde(default)]
  pub content_type: String,
  /// Whether the application asked to be shown with tearing.
  #[serde(default)]
  pub tearing_hint: bool,
  /// Hex identifier for the `stableid:` window selector, without `0x`.
  #[serde(default)]
  pub stable_id: String,
}

/// How much of the monitor a window takes over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(from = "RawFullscreenMode")]
#[non_exhaustive]
pub enum FullscreenMode {
  /// Not fullscreen.
  #[default]
  None,
  /// Fills the space left by bars and gaps.
  Maximized,
  /// Covers the whole monitor.
  Fullscreen,
  /// A mode this crate does not know, by its number.
  Other(i64),
}

/// Wire shape of [`FullscreenMode`]. Hyprland before 0.42 sends a bool.
#[derive(Deserialize)]
#[serde(untagged)]
enum RawFullscreenMode {
  Number(i64),
  Bool(bool),
}

impl From<RawFullscreenMode> for FullscreenMode {
  fn from(raw: RawFullscreenMode) -> Self {
    match raw {
      RawFullscreenMode::Number(0) | RawFullscreenMode::Bool(false) => Self::None,
      RawFullscreenMode::Number(1) => Self::Maximized,
      RawFullscreenMode::Number(2) | RawFullscreenMode::Bool(true) => Self::Fullscreen,
      RawFullscreenMode::Number(other) => Self::Other(other),
    }
  }
}

/// Reads a window's mode. Hyprland before 0.42 sends `fullscreen: true` for a
/// maximized window too, and tells it apart with a `fullscreenMode` of 1.
fn fullscreen<'de, D: Deserializer<'de>>(deserializer: D) -> Result<FullscreenMode, D::Error> {
  /// Wire shape of the fields that hold the mode.
  #[derive(Deserialize)]
  #[serde(rename_all = "camelCase")]
  struct Wire {
    #[serde(default)]
    fullscreen: FullscreenMode,
    fullscreen_mode: Option<i64>,
  }

  let wire = Wire::deserialize(deserializer)?;

  Ok(match (wire.fullscreen, wire.fullscreen_mode) {
    (FullscreenMode::Fullscreen, Some(1)) => FullscreenMode::Maximized,
    (mode, _) => mode,
  })
}

/// Something drawn around a window, from
/// [`Decorations`](crate::query::Decorations).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct Decoration {
  /// Name, such as `Border`, `Drop Shadow` or `GroupBar`. Plugins add their
  /// own.
  #[serde(rename = "decorationName")]
  pub name: String,
  /// Order of placement. The highest is placed first.
  #[serde(default)]
  pub priority: i64,
}
