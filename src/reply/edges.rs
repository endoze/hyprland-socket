//! Sizes per side.

/// A size for each side of a rectangle, in layout pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Edges {
  /// Top side.
  pub top: i64,
  /// Right side.
  pub right: i64,
  /// Bottom side.
  pub bottom: i64,
  /// Left side.
  pub left: i64,
}

impl Edges {
  /// Takes the sides clockwise from the top, as CSS does.
  pub fn new(top: i64, right: i64, bottom: i64, left: i64) -> Self {
    Self {
      top,
      right,
      bottom,
      left,
    }
  }
}
