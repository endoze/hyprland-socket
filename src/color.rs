//! Colours, as requests take them.

use std::fmt;

/// A colour with transparency. Displays as Hyprland's `rgba(RRGGBBAA)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
  red: u8,
  green: u8,
  blue: u8,
  alpha: u8,
}

impl Color {
  /// An opaque colour.
  pub const fn rgb(red: u8, green: u8, blue: u8) -> Self {
    Self::rgba(red, green, blue, u8::MAX)
  }

  /// A colour whose `alpha` goes from 0, invisible, to 255, opaque.
  pub const fn rgba(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
    Self {
      red,
      green,
      blue,
      alpha,
    }
  }
}

impl fmt::Display for Color {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let Self {
      red,
      green,
      blue,
      alpha,
    } = self;

    write!(f, "rgba({red:02x}{green:02x}{blue:02x}{alpha:02x})")
  }
}
