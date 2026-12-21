//! Dispatchers that move the cursor (`hl.dsp.cursor`).

use super::macros::{dispatchers, words};
use crate::WindowSelector;

words! {
  /// A corner of a window.
  Corner {
    /// Bottom left.
    BottomLeft = 0,
    /// Bottom right.
    BottomRight = 1,
    /// Top right.
    TopRight = 2,
    /// Top left.
    TopLeft = 3,
  }
}

dispatchers! {
  /// Moves the cursor to a position in the layout of all monitors.
  Move(x: i32, y: i32) = "hl.dsp.cursor.move" {}

  /// Moves the cursor to a corner of a window.
  MoveToCorner(corner: Corner) = "hl.dsp.cursor.move_to_corner" {
    /// The window, instead of the focused one.
    window: WindowSelector,
  }
}
