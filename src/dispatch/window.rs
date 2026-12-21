//! Dispatchers that act on one window (`hl.dsp.window`).
//!
//! Those with a `window` setter act on the focused window unless told
//! otherwise. If the window they are given does not exist, most do nothing
//! and still succeed, so `Ok` does not prove that a window was found.
//!
//! Hyprland has one function each for moving, swapping and resizing, whose
//! arguments decide what it does. Here each way is a dispatcher of its own,
//! such as [`MoveTo`] and [`MoveToWorkspace`].

use super::lua::{Call, ToLua};
use super::macros::{dispatchers, words};
use super::{Direction, Dispatch, MonitorSelector, ToggleAction, WorkspaceSelector};
use crate::WindowSelector;

pub use super::prop::{FlagChange, FloatChange, IdleInhibit, IntChange, Prop, PropFlag, SetProp};

words! {
  /// A way for a window to cover its monitor.
  FullscreenKind {
    /// Covers the whole monitor. Hyprland's default.
    Fullscreen = "fullscreen",
    /// Covers the monitor except for bars and gaps.
    Maximized = "maximized",
  }
}

words! {
  /// What to do with a fullscreen state.
  FullscreenAction {
    /// Enter it, or leave it if the window is in it.
    Toggle = "toggle",
    /// Enter it.
    Set = "set",
    /// Leave it if the window is in it.
    Unset = "unset",
  }
}

words! {
  /// A fullscreen state for [`FullscreenState`].
  FullscreenLevel {
    /// Leave the state as it is. Hyprland never sees a window as being in a
    /// state with this in it, so [`FullscreenAction::Unset`] does nothing, and
    /// sending the same [`FullscreenAction::Set`] twice can end the state. Pass
    /// both levels instead where you know them.
    Keep = -1,
    /// Not fullscreen.
    None = 0,
    /// Covering the monitor except for bars and gaps.
    Maximized = 1,
    /// Covering the whole monitor.
    Fullscreen = 2,
  }
}

words! {
  /// A place in the stack of floating windows.
  ZOrder {
    /// Above the others.
    Top = "top",
    /// Below the others.
    Bottom = "bottom",
  }
}

/// A change to a window's tags.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TagChange {
  /// Adds the tag.
  Add(String),
  /// Removes the tag.
  Remove(String),
  /// Removes the tag if the window has it, and adds it if not. The tag must
  /// not start with `+` or `-`.
  Toggle(String),
}

impl ToLua for TagChange {
  fn to_lua(&self) -> String {
    match self {
      Self::Add(tag) => format!("+{tag}").to_lua(),
      Self::Remove(tag) => format!("-{tag}").to_lua(),
      Self::Toggle(tag) => tag.to_lua(),
    }
  }
}

dispatchers! {
  /// Asks a window to close.
  Close = "hl.dsp.window.close" {
    /// The window to close, instead of the focused one.
    window: WindowSelector,
  }

  /// Kills the process that owns a window with `SIGKILL`.
  Kill = "hl.dsp.window.kill" {
    /// The window whose process to kill, instead of the focused one.
    window: WindowSelector,
  }

  /// Sends a signal, from 1 to 31, to the process that owns a window.
  Signal(signal: u8) = "hl.dsp.window.signal" {
    /// The window whose process to signal, instead of the focused one.
    window: WindowSelector,
  }

  /// Makes a window floating or tiled.
  Float = "hl.dsp.window.float" {
    /// Whether to float the window, tile it, or switch between the two.
    action: ToggleAction,
    /// The window to change, instead of the focused one.
    window: WindowSelector,
  }

  /// Makes a window fullscreen or maximized, or restores it. By default,
  /// toggles fullscreen.
  Fullscreen = "hl.dsp.window.fullscreen" {
    /// How the window covers the monitor.
    mode: FullscreenKind,
    /// Whether to enter the mode, leave it, or switch.
    action: FullscreenAction,
    /// Whether the layout may handle the request in its own way. Hyprland's
    /// default is `true`.
    layout_aware: bool,
    /// The window to change, instead of the focused one.
    window: WindowSelector,
  }

  /// Sets apart how Hyprland shows a window (`internal`) and what it tells the
  /// application (`client`).
  FullscreenState(internal: FullscreenLevel, client: FullscreenLevel)
    = "hl.dsp.window.fullscreen_state"
  {
    /// Whether to enter the state, leave it, or switch. Hyprland's default is
    /// [`FullscreenAction::Set`].
    action: FullscreenAction,
    /// Whether the layout may handle the request in its own way. Hyprland's
    /// default is `true`.
    layout_aware: bool,
    /// The window to change, instead of the focused one.
    window: WindowSelector,
  }

  /// Makes a tiled window keep its floating size within its tile, or fill it.
  Pseudo = "hl.dsp.window.pseudo" {
    /// Whether to turn pseudotiling on, off, or switch.
    action: ToggleAction,
    /// The window to change, instead of the focused one.
    window: WindowSelector,
  }

  /// Moves a window in a direction.
  MoveDirection(direction: Direction) = "hl.dsp.window.move" {
    /// Whether to move into and out of groups on the way. Hyprland's default
    /// is `false`.
    group_aware: bool,
    /// The window to move, instead of the focused one.
    window: WindowSelector,
  }

  /// Moves a floating window to a position in the layout of all monitors.
  /// Does nothing to a tiled one, but still succeeds.
  MoveTo(x: i32, y: i32) = "hl.dsp.window.move" {
    /// The window to move, instead of the focused one.
    window: WindowSelector,
  }

  /// Moves a floating window by an offset. Does nothing to a tiled one, but
  /// still succeeds.
  MoveBy(x: i32, y: i32) = "hl.dsp.window.move", relative = true {
    /// The window to move, instead of the focused one.
    window: WindowSelector,
  }

  /// Moves a window to a workspace, creating it if needed.
  MoveToWorkspace(workspace: WorkspaceSelector) = "hl.dsp.window.move" {
    /// Whether focus goes with the window. Hyprland's default is `true`.
    follow: bool,
    /// The window to move, instead of the focused one.
    window: WindowSelector,
  }

  /// Moves a window to the workspace a monitor shows. Refused if there is no
  /// such monitor.
  MoveToMonitor(monitor: MonitorSelector) = "hl.dsp.window.move" {
    /// Whether focus goes with the window. Hyprland's default is `true`.
    follow: bool,
    /// The window to move, instead of the focused one.
    window: WindowSelector,
  }

  /// Moves a window into the group next to it, if there is one.
  MoveIntoGroup(into_group: Direction) = "hl.dsp.window.move" {
    /// The window to move, instead of the focused one.
    window: WindowSelector,
  }

  /// Moves a window into the group next to it, making the neighbouring window
  /// a group if it is not in one.
  MoveIntoOrCreateGroup(into_or_create_group: Direction) = "hl.dsp.window.move" {
    /// The window to move, instead of the focused one.
    window: WindowSelector,
  }

  /// Swaps a window with its neighbour in a direction.
  SwapDirection(direction: Direction) = "hl.dsp.window.swap" {
    /// The window to swap, instead of the focused one.
    window: WindowSelector,
  }

  /// Swaps a window with another one, the `target`. Refused if there is no
  /// such target.
  SwapWith(target: WindowSelector) = "hl.dsp.window.swap" {
    /// The window to swap, instead of the focused one.
    window: WindowSelector,
  }

  /// Swaps a window with the next one on its workspace, counting floating
  /// windows. A tiled window swapped with a floating one becomes floating.
  SwapNext = "hl.dsp.window.swap", next = true {
    /// The window to swap, instead of the focused one.
    window: WindowSelector,
  }

  /// Swaps a window with the previous one on its workspace, counting floating
  /// windows. A tiled window swapped with a floating one becomes floating.
  SwapPrev = "hl.dsp.window.swap", prev = true {
    /// The window to swap, instead of the focused one.
    window: WindowSelector,
  }

  /// Centres a floating window on its monitor. Refused if there is no such
  /// window or it is not floating.
  Center = "hl.dsp.window.center" {
    /// The window to centre, instead of the focused one.
    window: WindowSelector,
  }

  /// Changes a window's tags.
  Tag(tag: TagChange) = "hl.dsp.window.tag" {
    /// The window to tag, instead of the focused one.
    window: WindowSelector,
  }

  /// Removes all of a window's tags.
  ClearTags = "hl.dsp.window.clear_tags" {
    /// The window to change, instead of the focused one.
    window: WindowSelector,
  }

  /// Shows or hides the window that the focused window swallowed.
  ToggleSwallow = "hl.dsp.window.toggle_swallow" {}

  /// Pins a floating window, which shows it on every workspace. Refused if the
  /// window is tiled or fullscreen.
  Pin = "hl.dsp.window.pin" {
    /// Whether to pin the window, unpin it, or switch.
    action: ToggleAction,
    /// The window to change, instead of the focused one.
    window: WindowSelector,
  }

  /// Raises the focused window above the others. [`AlterZorder`] does the same
  /// for any window.
  BringToTop = "hl.dsp.window.bring_to_top" {}

  /// Raises a window above the others or lowers it below them.
  AlterZorder(mode: ZOrder) = "hl.dsp.window.alter_zorder" {
    /// The window to change, instead of the focused one.
    window: WindowSelector,
  }

  /// Keeps other windows from joining the focused window's group. Does nothing
  /// if that window is not in a group.
  DenyFromGroup = "hl.dsp.window.deny_from_group" {
    /// Whether to deny them, allow them, or switch.
    action: ToggleAction,
  }

  /// Moves a window with the mouse while a key binding is held. Of no use
  /// over IPC, where it only ends a drag in progress.
  Drag = "hl.dsp.window.drag" {}

  /// Resizes a window with the mouse while a key binding is held. Of no use
  /// over IPC, where it only ends a drag in progress.
  DragResize = "hl.dsp.window.resize" {
    /// Forces the aspect ratio to be kept, or not to be. Without it, the
    /// window's own rules decide.
    keep_aspect_ratio: bool,
  }

  /// Resizes a window to a size of at least 1 by 1. Refused if the window is
  /// fullscreen.
  ResizeTo(x: u32, y: u32) = "hl.dsp.window.resize" {
    /// The window to resize, instead of the focused one.
    window: WindowSelector,
  }

  /// Grows a window by an amount, or shrinks it if negative. Refused if the
  /// window is fullscreen.
  ResizeBy(x: i32, y: i32) = "hl.dsp.window.resize", relative = true {
    /// The window to resize, instead of the focused one.
    window: WindowSelector,
  }
}

/// Moves a window out of its group. Refused if it is not in one.
///
/// Renders `hl.dsp.window.move`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MoveOutOfGroup {
  direction: Option<Direction>,
  window: Option<WindowSelector>,
}

impl MoveOutOfGroup {
  /// Moves the focused window out, to wherever Hyprland puts it.
  pub fn new() -> Self {
    Self::default()
  }

  /// Sets the side of the group the window ends up on.
  #[must_use]
  pub fn direction(mut self, direction: Direction) -> Self {
    self.direction = Some(direction);

    self
  }

  /// The window to move, instead of the focused one.
  #[must_use]
  pub fn window(mut self, window: impl Into<WindowSelector>) -> Self {
    self.window = Some(window.into());

    self
  }
}

impl From<MoveOutOfGroup> for Dispatch {
  fn from(dispatcher: MoveOutOfGroup) -> Self {
    let call = Call::new("hl.dsp.window.move");
    let call = match dispatcher.direction {
      Some(direction) => call.field("out_of_group", &direction),
      None => call.field("out_of_group", &true),
    };

    Self::call(call.optional("window", dispatcher.window.as_ref()))
  }
}

/// The windows [`CycleNext`] stops at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CycleFilter {
  /// Tiled windows only.
  Tiled,
  /// Floating windows only.
  Floating,
}

/// Focuses the next window on the workspace. If the window to start from does
/// not exist, focuses the first window of the current workspace instead.
///
/// Renders `hl.dsp.window.cycle_next`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CycleNext {
  next: Option<bool>,
  only: Option<CycleFilter>,
  window: Option<WindowSelector>,
}

impl CycleNext {
  /// Goes from the focused window to the one after it.
  pub fn new() -> Self {
    Self::default()
  }

  /// Whether to go forwards. Hyprland's default is `true`.
  #[must_use]
  pub fn next(mut self, next: bool) -> Self {
    self.next = Some(next);

    self
  }

  /// Skips windows of the other kind.
  #[must_use]
  pub fn only(mut self, only: CycleFilter) -> Self {
    self.only = Some(only);

    self
  }

  /// The window to start from, instead of the focused one.
  #[must_use]
  pub fn window(mut self, window: impl Into<WindowSelector>) -> Self {
    self.window = Some(window.into());

    self
  }
}

impl From<CycleNext> for Dispatch {
  fn from(dispatcher: CycleNext) -> Self {
    let call = Call::new("hl.dsp.window.cycle_next").optional("next", dispatcher.next.as_ref());
    let call = match dispatcher.only {
      Some(CycleFilter::Tiled) => call.field("tiled", &true),
      Some(CycleFilter::Floating) => call.field("floating", &true),
      None => call,
    };

    Self::call(call.optional("window", dispatcher.window.as_ref()))
  }
}
