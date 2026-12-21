//! Animations and their curves.

use serde::Deserialize;

/// The animation settings from [`query::Animations`](crate::query::Animations).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(from = "RawAnimations")]
#[non_exhaustive]
pub struct Animations {
  /// Every animation, whether set in the config or not.
  pub animations: Vec<Animation>,
  /// Every curve an animation can use.
  pub beziers: Vec<Bezier>,
}

/// Wire shape of [`Animations`], a two-element array.
#[derive(Deserialize)]
struct RawAnimations(Vec<Animation>, Vec<Bezier>);

impl From<RawAnimations> for Animations {
  fn from(RawAnimations(animations, beziers): RawAnimations) -> Self {
    Self {
      animations,
      beziers,
    }
  }
}

/// The settings of one animation. One that is not overridden follows its
/// parent, and its own speed and curve mean nothing.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Animation {
  /// Name, such as `windowsIn`.
  pub name: String,
  /// Whether the config sets it.
  #[serde(default)]
  pub overridden: bool,
  /// Name of its curve in [`Animations::beziers`].
  #[serde(default)]
  pub bezier: String,
  /// Whether it plays.
  #[serde(default)]
  pub enabled: bool,
  /// Duration in tenths of a second.
  #[serde(default)]
  pub speed: f64,
  /// Style, such as `popin 60%`, or empty.
  #[serde(default)]
  pub style: String,
}

/// A cubic Bézier curve from (0, 0) to (1, 1), given by its two control
/// points. Older Hyprland versions report only the name, and the points read
/// as 0.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Bezier {
  /// Name, as used in [`Animation::bezier`].
  pub name: String,
  /// Horizontal position of the first point.
  #[serde(default, rename = "X0")]
  pub x0: f64,
  /// Vertical position of the first point.
  #[serde(default, rename = "Y0")]
  pub y0: f64,
  /// Horizontal position of the second point.
  #[serde(default, rename = "X1")]
  pub x1: f64,
  /// Vertical position of the second point.
  #[serde(default, rename = "Y1")]
  pub y1: f64,
}
