//! Input devices.

use super::wire;
use serde::Deserialize;

/// The input devices from [`query::Devices`](crate::query::Devices).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Devices {
  /// Every mouse, touchpad and other pointer.
  #[serde(default)]
  pub mice: Vec<Mouse>,
  /// Every keyboard Hyprland knows about.
  #[serde(default)]
  pub keyboards: Vec<Keyboard>,
  /// Drawing tablets, their button pads and their tools.
  #[serde(default)]
  pub tablets: Vec<Tablet>,
  /// Touchscreens.
  #[serde(default)]
  pub touch: Vec<InputDevice>,
  /// Switches, such as a laptop's lid.
  #[serde(default)]
  pub switches: Vec<InputDevice>,
}

/// A device that reports nothing beyond its identity.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct InputDevice {
  /// Device address in `0x` hex form.
  pub address: String,
  /// Device name.
  #[serde(default)]
  pub name: String,
}

/// A pointer device.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Mouse {
  /// Device address in `0x` hex form.
  pub address: String,
  /// Device name.
  pub name: String,
  /// libinput's default acceleration speed, from -1 to 1.
  #[serde(default)]
  pub default_speed: f64,
  /// Scroll factor set for this device, if any.
  #[serde(default, deserialize_with = "wire::scroll_factor")]
  pub scroll_factor: Option<f64>,
}

/// A keyboard. The XKB fields are empty where the config sets nothing.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct Keyboard {
  /// Device address in `0x` hex form.
  #[serde(default)]
  pub address: String,
  /// Device name, as accepted by
  /// [`SwitchXkbLayout`](crate::command::SwitchXkbLayout).
  pub name: String,
  /// XKB rules.
  #[serde(default)]
  pub rules: String,
  /// XKB model.
  #[serde(default)]
  pub model: String,
  /// XKB layouts, separated by commas, such as `us,de`.
  #[serde(default)]
  pub layout: String,
  /// XKB variant of each layout, separated by commas.
  #[serde(default)]
  pub variant: String,
  /// XKB options, separated by commas.
  #[serde(default)]
  pub options: String,
  /// Index of the active layout in [`Self::layout`]. Older Hyprland versions
  /// do not report it.
  pub active_layout_index: Option<u32>,
  /// Human-readable name of the active layout, such as `English (US)`.
  pub active_keymap: String,
  /// Whether caps lock is on.
  #[serde(default, rename = "capsLock")]
  pub caps_lock: bool,
  /// Whether num lock is on.
  #[serde(default, rename = "numLock")]
  pub num_lock: bool,
  /// Whether this is the main keyboard.
  #[serde(default)]
  pub main: bool,
}

/// A drawing tablet or something that belongs with one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(from = "RawTablet")]
#[non_exhaustive]
pub enum Tablet {
  /// The tablet itself.
  #[non_exhaustive]
  Tablet {
    /// Device address in `0x` hex form.
    address: String,
    /// Device name.
    name: String,
  },
  /// A tablet's buttons, rings and strips.
  #[non_exhaustive]
  Pad {
    /// Device address in `0x` hex form.
    address: String,
    /// The tablet it is part of, if known.
    belongs_to: Option<InputDevice>,
  },
  /// A pen or other tool.
  #[non_exhaustive]
  Tool {
    /// Device address in `0x` hex form.
    address: String,
  },
  /// A kind this crate does not know.
  #[non_exhaustive]
  Other {
    /// Device address in `0x` hex form.
    address: String,
    /// What Hyprland calls the kind.
    kind: String,
  },
}

/// Wire shape of [`Tablet`]. Only a tablet itself has no `type`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTablet {
  address: String,
  #[serde(rename = "type")]
  kind: Option<String>,
  #[serde(default)]
  name: String,
  belongs_to: Option<InputDevice>,
}

impl From<RawTablet> for Tablet {
  fn from(raw: RawTablet) -> Self {
    let address = raw.address;

    match raw.kind.as_deref() {
      None => Self::Tablet {
        address,
        name: raw.name,
      },
      Some("tabletPad") => Self::Pad {
        address,
        belongs_to: raw.belongs_to.filter(|tablet| tablet.address != "0x0"),
      },
      Some("tabletTool") => Self::Tool { address },
      Some(kind) => Self::Other {
        address,
        kind: kind.to_owned(),
      },
    }
  }
}
