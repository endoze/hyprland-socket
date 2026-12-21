//! Layer surfaces: bars, wallpapers, notifications and overlays.

use serde::Deserialize;

/// One monitor's layer surfaces from [`Layers`](crate::query::Layers), by
/// level from the lowest to the highest.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(from = "RawMonitorLayers")]
#[non_exhaustive]
pub struct MonitorLayers {
  /// Below everything, such as a wallpaper.
  pub background: Vec<Layer>,
  /// Above the background and below windows.
  pub bottom: Vec<Layer>,
  /// Above windows, such as a bar.
  pub top: Vec<Layer>,
  /// Above everything, such as a volume popup.
  pub overlay: Vec<Layer>,
}

/// A layer surface.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Layer {
  /// Surface address in `0x` hex form.
  pub address: String,
  /// Horizontal position in layout coordinates.
  #[serde(default)]
  pub x: f64,
  /// Vertical position in layout coordinates.
  #[serde(default)]
  pub y: f64,
  /// Width.
  #[serde(default, rename = "w")]
  pub width: f64,
  /// Height.
  #[serde(default, rename = "h")]
  pub height: f64,
  /// Opacity from 0 to 1. Older Hyprland versions do not send it, which
  /// reads as 1.
  #[serde(default = "opaque")]
  pub alpha: f64,
  /// Name the application gave the surface.
  #[serde(default)]
  pub namespace: String,
  /// Owning process ID.
  #[serde(default)]
  pub pid: i64,
}

/// Opacity of a layer that reports none.
fn opaque() -> f64 {
  1.0
}

/// Wire shape of [`MonitorLayers`].
#[derive(Deserialize)]
struct RawMonitorLayers {
  levels: RawLevels,
}

/// Layer surfaces by level number.
#[derive(Deserialize)]
struct RawLevels {
  #[serde(default, rename = "0")]
  background: Vec<Layer>,
  #[serde(default, rename = "1")]
  bottom: Vec<Layer>,
  #[serde(default, rename = "2")]
  top: Vec<Layer>,
  #[serde(default, rename = "3")]
  overlay: Vec<Layer>,
}

impl From<RawMonitorLayers> for MonitorLayers {
  fn from(raw: RawMonitorLayers) -> Self {
    let RawLevels {
      background,
      bottom,
      top,
      overlay,
    } = raw.levels;

    Self {
      background,
      bottom,
      top,
      overlay,
    }
  }
}
