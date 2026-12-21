//! The cursor.

use serde::Deserialize;

/// Where the cursor is, in layout coordinates, from
/// [`query::CursorPosition`](crate::query::CursorPosition).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct CursorPosition {
  /// Horizontal position.
  pub x: i32,
  /// Vertical position.
  pub y: i32,
}
