//! Dispatchers, and the command that runs them.
//!
//! Every function in Hyprland 0.57's `hl.dsp` table has a type here: the
//! top-level ones in this module, and the rest in [`window`], [`workspace`],
//! [`group`] and [`cursor`]. A function that does different things depending
//! on its arguments has a type for each. Constructors take the arguments a
//! dispatcher needs, and setters the optional ones, which are left out of the
//! call unless set.
//!
//! ```
//! use hyprland_socket::{Request, WindowSelector};
//! use hyprland_socket::dispatch::window::MoveToWorkspace;
//! use hyprland_socket::dispatch::{Dispatch, WorkspaceSelector};
//!
//! let command = Dispatch::from(
//!   MoveToWorkspace::new(WorkspaceSelector::address("special:chat"))
//!     .follow(false)
//!     .window(WindowSelector::address("0x5581c0a10040")),
//! );
//!
//! assert_eq!(
//!   command.encode(),
//!   "dispatch hl.dsp.window.move({ workspace = \"special:chat\", \
//!    follow = false, window = \"address:0x5581c0a10040\" })"
//! );
//! ```
//!
//! # What a reply means
//!
//! Hyprland refuses dispatchers unless its config is written in Lua. That and
//! any other refusal is [`Error::Rejected`](crate::Error::Rejected), holding
//! Hyprland's message.
//!
//! Success does not prove that the target existed: most window dispatchers
//! given a window that is not there do nothing and still succeed. Those that
//! refuse instead say so in their documentation.
//!
//! # Older syntax
//!
//! Typed dispatchers render only Lua, which Hyprland before 0.57 does not
//! understand. Send its `name args` text with [`Dispatch::raw`].
//!
//! # Strings
//!
//! Text given to a typed dispatcher is escaped, so it cannot change the call.
//! Hyprland reads a string only up to its first NUL character.

mod args;
pub mod cursor;
mod exec;
mod gradient;
pub mod group;
mod lua;
mod macros;
mod prop;
mod selector;
pub mod window;
pub mod workspace;

pub use args::{Direction, Key, KeyState, Modifier, Modifiers, ToggleAction};
pub use exec::{ExecCmd, RuleValue};
pub use gradient::Gradient;
pub use selector::{MonitorSelector, Step, WorkspaceAddress, WorkspaceSelector};

use crate::request::{Request, decode_ok};
use crate::{Result, WindowSelector};
use lua::Call;
use macros::dispatchers;
use std::time::Duration;

/// Runs a dispatcher (`dispatch`). Made from any type in this module, or from
/// text as by [`Dispatch::raw`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispatch {
  dispatcher: String,
}

impl Dispatch {
  /// Runs `dispatcher` as written, without escaping anything. Hyprland 0.57
  /// takes a Lua expression such as `hl.dsp.focus({ workspace = "2" })`. This
  /// is also how to use the older text syntax, such as `workspace 2`, on the
  /// versions before that.
  pub fn raw(dispatcher: impl Into<String>) -> Self {
    Self {
      dispatcher: dispatcher.into(),
    }
  }

  /// Runs the dispatcher that `call` returns.
  fn call(call: Call) -> Self {
    Self::raw(call.render())
  }
}

impl From<&str> for Dispatch {
  /// Takes `dispatcher` as written, as by [`Dispatch::raw`].
  fn from(dispatcher: &str) -> Self {
    Self::raw(dispatcher)
  }
}

impl From<&String> for Dispatch {
  /// Takes `dispatcher` as written, as by [`Dispatch::raw`].
  fn from(dispatcher: &String) -> Self {
    Self::raw(dispatcher)
  }
}

impl From<String> for Dispatch {
  /// Takes `dispatcher` as written, as by [`Dispatch::raw`].
  fn from(dispatcher: String) -> Self {
    Self::raw(dispatcher)
  }
}

impl Request for Dispatch {
  type Reply = ();

  fn encode(&self) -> String {
    format!("dispatch {}", self.dispatcher)
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

dispatchers! {
  /// Runs a command with `/bin/sh -c`, without reading window rules from it.
  /// `Ok` means the shell started, not that the command worked.
  ExecRaw[command: String] = "hl.dsp.exec_raw" {}

  /// Quits Hyprland, ending the session.
  Exit = "hl.dsp.exit" {}

  /// Reloads the config, after replying.
  ReloadConfig = "hl.dsp.reload_config" {}

  /// Switches to a submap (bind mode). `reset` returns to the default one.
  Submap[name: String] = "hl.dsp.submap" {}

  /// Sends the last key pressed to a window, as a press and a release. Meant
  /// for key bindings. Refused if there is no such window.
  Pass(window: WindowSelector) = "hl.dsp.pass" {}

  /// Presses and releases a key with modifiers held.
  SendShortcut(mods: Modifiers, key: Key) = "hl.dsp.send_shortcut" {
    /// The window to send it to, instead of the focused one. Refused if there
    /// is no such window.
    window: WindowSelector,
  }

  /// Sends one key transition with modifiers held.
  SendKeyState(mods: Modifiers, key: Key, state: KeyState) = "hl.dsp.send_key_state" {
    /// The window to send it to, instead of the focused one. Refused if there
    /// is no such window.
    window: WindowSelector,
  }

  /// Sends a message to the current workspace's layout, such as
  /// `togglesplit` for dwindle or `swapwithmaster` for master.
  Layout[message: String] = "hl.dsp.layout" {}

  /// Switches monitors on or off, leaving them connected.
  Dpms = "hl.dsp.dpms" {
    /// What to do. Toggling flips each monitor on its own.
    action: ToggleAction,
    /// The only monitor to switch. Without it, or if there is no such
    /// monitor, Hyprland switches all of them. Pick it by
    /// [`MonitorSelector::Name`], because [`MonitorSelector::Id`] can miss a
    /// monitor that is there.
    monitor: MonitorSelector,
  }

  /// Emits a `custom` event carrying `data` on the event socket.
  Event[data: String] = "hl.dsp.event" {}

  /// Triggers a global shortcut, named `appid:id`, that an application
  /// registered. `Ok` even if there is no such shortcut.
  Global[name: String] = "hl.dsp.global" {}

  /// Applies the config to every monitor again, setting each one up afresh.
  ForceRendererReload = "hl.dsp.force_renderer_reload" {}

  /// Makes idle timers behave as if the session had been idle this long.
  ForceIdle[time: Duration] = "hl.dsp.force_idle" {}

  /// Takes input back from an application that captured it.
  ReleaseInputCapture = "hl.dsp.release_input_capture" {}

  /// Does nothing.
  NoOp = "hl.dsp.no_op" {}

  /// Focuses the nearest window in a direction.
  FocusDirection(direction: Direction) = "hl.dsp.focus" {}

  /// Focuses a monitor. Refused if there is no such monitor.
  FocusMonitor(monitor: MonitorSelector) = "hl.dsp.focus" {}

  /// Shows a workspace, creating it if needed. A special workspace is opened,
  /// not toggled.
  FocusWorkspace(workspace: WorkspaceSelector) = "hl.dsp.focus" {
    /// Whether to bring the workspace to the focused monitor instead of
    /// focusing the monitor it is on. Hyprland's default is `false`.
    on_current_monitor: bool,
  }

  /// Focuses a window. Refused if there is no such window.
  FocusWindow(window: WindowSelector) = "hl.dsp.focus" {}

  /// Focuses the window asking for attention, or else the last focused one.
  FocusUrgentOrLast = "hl.dsp.focus", urgent_or_last = true {}

  /// Focuses the window that had focus before the current one.
  FocusLast = "hl.dsp.focus", last = true {}
}
