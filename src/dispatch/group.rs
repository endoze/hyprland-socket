//! Dispatchers that act on window groups (`hl.dsp.group`).
//!
//! Moving a window into or out of a group is in [`window`](super::window).

use super::ToggleAction;
use super::macros::dispatchers;
use crate::WindowSelector;

dispatchers! {
  /// Makes a window a group, or dissolves the group it is in.
  Toggle = "hl.dsp.group.toggle" {
    /// The window whose group to toggle, instead of the focused one.
    window: WindowSelector,
  }

  /// Shows the next window of a group.
  Next = "hl.dsp.group.next" {
    /// A window in the group, instead of the focused one.
    window: WindowSelector,
  }

  /// Shows the previous window of a group.
  Prev = "hl.dsp.group.prev" {
    /// A window in the group, instead of the focused one.
    window: WindowSelector,
  }

  /// Shows the window at a place in a group, counting from 1. Place 0 is the
  /// last one. Refused if the group is smaller than that.
  Active(index: u32) = "hl.dsp.group.active" {
    /// A window in the group, instead of the focused one.
    window: WindowSelector,
  }

  /// Moves the focused window one place within its group.
  MoveWindow = "hl.dsp.group.move_window" {
    /// Whether to move towards the end. Hyprland's default is `true`.
    forward: bool,
  }

  /// Locks a group, so that windows cannot be moved into or out of it.
  Lock = "hl.dsp.group.lock" {
    /// Whether to lock the group, unlock it, or switch.
    action: ToggleAction,
    /// A window in the group, instead of the focused one. Refused if there is
    /// no such window.
    window: WindowSelector,
  }

  /// Locks all groups.
  LockAll = "hl.dsp.group.lock", all = true {
    /// Whether to lock the groups, unlock them, or switch.
    action: ToggleAction,
  }

  /// Locks the focused window's group. Hyprland 0.57 has deprecated this in
  /// favour of [`Lock`], and each use adds a warning to its list of deprecated
  /// config.
  LockActive = "hl.dsp.group.lock_active" {
    /// Whether to lock the group, unlock it, or switch.
    action: ToggleAction,
  }
}
