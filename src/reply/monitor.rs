//! Monitors.

use super::{Edges, WorkspaceRef, wire};
use serde::{Deserialize, Deserializer};

/// A monitor as listed by [`Monitors`](crate::query::Monitors) and
/// [`AllMonitors`](crate::query::AllMonitors).
///
/// Each `*_blocked_by` list holds Hyprland's codes for what stands in the
/// way, such as `WINDOWED` or `USER`. It is empty when nothing does.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Monitor {
  /// Hyprland's numeric monitor ID.
  pub id: i64,
  /// Connector name, such as `DP-1`.
  pub name: String,
  /// Make, model and serial number in one string, without commas.
  #[serde(default)]
  pub description: String,
  /// Manufacturer, or empty.
  #[serde(default)]
  pub make: String,
  /// Model, or empty.
  #[serde(default)]
  pub model: String,
  /// Serial number, or empty.
  #[serde(default)]
  pub serial: String,
  /// Width in pixels, before scaling.
  #[serde(default)]
  pub width: i32,
  /// Height in pixels, before scaling.
  #[serde(default)]
  pub height: i32,
  /// Width in millimetres.
  #[serde(default)]
  pub physical_width: i32,
  /// Height in millimetres.
  #[serde(default)]
  pub physical_height: i32,
  /// Refresh rate in Hz.
  #[serde(default)]
  pub refresh_rate: f64,
  /// Horizontal position in the layout.
  #[serde(default)]
  pub x: i32,
  /// Vertical position in the layout.
  #[serde(default)]
  pub y: i32,
  /// The workspace the monitor shows. On a disabled monitor its address and
  /// name are empty.
  pub active_workspace: WorkspaceRef,
  /// The special workspace open over it, if any.
  #[serde(default, deserialize_with = "open_workspace")]
  pub special_workspace: Option<WorkspaceRef>,
  /// Space that bars and other layers keep free of windows.
  #[serde(default, deserialize_with = "wire::reserved")]
  pub reserved: Edges,
  /// Scale factor.
  #[serde(default)]
  pub scale: f64,
  /// Rotation and flip as a `wl_output` transform, 0 to 7.
  #[serde(default)]
  pub transform: i32,
  /// Whether this monitor has focus.
  #[serde(default)]
  pub focused: bool,
  /// Whether the monitor is powered on.
  #[serde(default)]
  pub dpms_status: bool,
  /// Whether adaptive sync is on right now.
  #[serde(default)]
  pub vrr: bool,
  /// Address of the window that is alone on the monitor, if one is.
  #[serde(default, deserialize_with = "wire::window")]
  pub solitary: Option<String>,
  /// Why no window counts as alone.
  #[serde(default, deserialize_with = "wire::or_default")]
  pub solitary_blocked_by: Vec<String>,
  /// Whether frames are being shown with tearing.
  #[serde(default)]
  pub actively_tearing: bool,
  /// Why tearing is not possible.
  #[serde(default, deserialize_with = "wire::or_default")]
  pub tearing_blocked_by: Vec<String>,
  /// Address of the window being scanned out directly, if one is.
  #[serde(default, deserialize_with = "wire::window")]
  pub direct_scanout_to: Option<String>,
  /// Why direct scanout is not possible.
  #[serde(default, deserialize_with = "wire::or_default")]
  pub direct_scanout_blocked_by: Vec<String>,
  /// Whether the monitor is turned off in the config.
  #[serde(default)]
  pub disabled: bool,
  /// Pixel format, such as `XRGB8888`, or `Invalid`.
  #[serde(default)]
  pub current_format: String,
  /// ID of the monitor this one mirrors, if any.
  #[serde(default, deserialize_with = "wire::mirrored_monitor")]
  pub mirror_of: Option<i64>,
  /// Supported modes, such as `2560x1440@143.97Hz`.
  #[serde(default)]
  pub available_modes: Vec<String>,
  /// Colour management preset, such as `srgb` or `hdr`.
  #[serde(default)]
  pub color_management_preset: String,
  /// Brightness factor for SDR content in HDR mode.
  #[serde(default)]
  pub sdr_brightness: f64,
  /// Saturation factor for SDR content in HDR mode.
  #[serde(default)]
  pub sdr_saturation: f64,
  /// Luminance of SDR black in nits.
  #[serde(default)]
  pub sdr_min_luminance: f64,
  /// Luminance of SDR white in nits.
  #[serde(default)]
  pub sdr_max_luminance: i64,
  /// Whether the cursor is drawn by the display hardware.
  #[serde(default)]
  pub hardware_cursors_in_use: bool,
  /// What the display and its connection can do.
  #[serde(default)]
  pub hardware_details: HardwareDetails,
}

/// What a monitor's hardware supports.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct HardwareDetails {
  /// What drives the monitor: `drm`, `headless`, `wayland`, or `?`.
  pub backend: String,
  /// Whether it reports HDR metadata.
  pub hdr: bool,
  /// Whether it reports its colour primaries.
  pub chroma: bool,
  /// Whether it supports the BT.2020 colour space.
  pub bt2020: bool,
  /// Whether it supports adaptive sync.
  pub vrr_capable: bool,
}

/// Reads a workspace reference that Hyprland sends with an empty name when
/// there is no workspace to refer to.
fn open_workspace<'de, D: Deserializer<'de>>(
  deserializer: D,
) -> Result<Option<WorkspaceRef>, D::Error> {
  let workspace = Option::<WorkspaceRef>::deserialize(deserializer)?;

  Ok(workspace.filter(|w| !w.name.is_empty()))
}
