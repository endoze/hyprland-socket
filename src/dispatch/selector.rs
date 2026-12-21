//! How dispatchers name the workspaces and monitors they act on. Windows are named
//! by [`WindowSelector`].

use super::args::Direction;
use super::lua::ToLua;
use crate::{EventWorkspace, Monitor, WindowSelector, Workspace, WorkspaceRef};

impl ToLua for WindowSelector {
  fn to_lua(&self) -> String {
    self.to_string().to_lua()
  }
}

/// A workspace address, as found in query replies and events: `2`,
/// `special:chat`, or the name of a named workspace. Any text is taken
/// literally, so a workspace named `next` or `+1` is reached by that name.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WorkspaceAddress(String);

impl WorkspaceAddress {
  /// Wraps an address.
  pub fn new(address: impl Into<String>) -> Self {
    Self(address.into())
  }
}

impl ToLua for WorkspaceAddress {
  /// Marks a named workspace with `name:`, since its bare address could read
  /// as another kind of selector.
  fn to_lua(&self) -> String {
    let address = &self.0;
    let numbered = !address.is_empty() && address.bytes().all(|b| b.is_ascii_digit());

    if numbered || address.starts_with("special:") {
      address.to_lua()
    } else {
      format!("name:{address}").to_lua()
    }
  }
}

impl From<&str> for WorkspaceAddress {
  fn from(address: &str) -> Self {
    Self::new(address)
  }
}

impl From<&String> for WorkspaceAddress {
  fn from(address: &String) -> Self {
    Self::new(address)
  }
}

impl From<String> for WorkspaceAddress {
  fn from(address: String) -> Self {
    Self::new(address)
  }
}

/// Which workspace in an ordered set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Step {
  /// This many places after the current one, or before it if negative.
  By(i32),
  /// The one at this place, counting from 1.
  Nth(u32),
}

impl Step {
  /// The step as written after the letter naming the set.
  fn suffix(self) -> String {
    match self {
      Self::By(offset) => format!("{offset:+}"),
      Self::Nth(place) => format!("~{place}"),
    }
  }
}

/// Picks one workspace, by address or by its place among others.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WorkspaceSelector {
  /// The workspace with this address.
  Address(WorkspaceAddress),
  /// The workspace whose ID differs from the current one's by this much, but
  /// is at least 1. Refused when the current workspace is not numbered.
  Relative(i32),
  /// One of the open workspaces, on any monitor.
  Open(Step),
  /// One of the open workspaces on the current monitor.
  OpenOnMonitor(Step),
  /// One of the workspaces on the current monitor, counting those that do not
  /// exist yet.
  OnMonitor(Step),
  /// The workspace focused before the current one.
  Previous,
  /// The workspace this monitor showed before the current one.
  PreviousPerMonitor,
  /// The workspace numbered one above the current one.
  Next,
  /// The first numbered workspace without windows.
  Empty {
    /// Skip workspaces bound to other monitors.
    on_monitor: bool,
    /// Only consider workspaces after the current one.
    after_current: bool,
  },
}

impl WorkspaceSelector {
  /// Picks the workspace with this address, as [`WorkspaceSelector::Address`].
  pub fn address(address: impl Into<WorkspaceAddress>) -> Self {
    Self::Address(address.into())
  }
}

impl From<WorkspaceAddress> for WorkspaceSelector {
  fn from(address: WorkspaceAddress) -> Self {
    Self::Address(address)
  }
}

impl ToLua for WorkspaceSelector {
  fn to_lua(&self) -> String {
    match self {
      Self::Address(address) => address.to_lua(),
      Self::Relative(offset) => format!("{offset:+}").to_lua(),
      Self::Open(step) => format!("e{}", step.suffix()).to_lua(),
      Self::OpenOnMonitor(step) => format!("m{}", step.suffix()).to_lua(),
      Self::OnMonitor(step) => format!("r{}", step.suffix()).to_lua(),
      Self::Previous => "previous".to_lua(),
      Self::PreviousPerMonitor => "previous_per_monitor".to_lua(),
      Self::Next => "next".to_lua(),
      Self::Empty {
        on_monitor,
        after_current,
      } => format!(
        "empty{}{}",
        if *on_monitor { "m" } else { "" },
        if *after_current { "n" } else { "" }
      )
      .to_lua(),
    }
  }
}

/// Lets a typed workspace stand for its address.
macro_rules! has_workspace_address {
  ($($type:ty),*) => {
    $(
      impl From<&$type> for WorkspaceAddress {
        fn from(workspace: &$type) -> Self {
          Self::new(&workspace.address)
        }
      }

      impl From<&$type> for WorkspaceSelector {
        fn from(workspace: &$type) -> Self {
          Self::address(workspace)
        }
      }
    )*
  };
}

has_workspace_address!(Workspace, WorkspaceRef, EventWorkspace);

/// Picks one monitor.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MonitorSelector {
  /// The focused monitor.
  Current,
  /// The nearest monitor in a direction from the focused one.
  Direction(Direction),
  /// The monitor this many places after the focused one, or before it if
  /// negative, wrapping around.
  Relative(i32),
  /// The monitor with this [`Monitor::id`]. Hyprland looks only for IDs below
  /// the number of monitors, so after one is unplugged it may not find another
  /// that is still there. [`MonitorSelector::Name`] always works.
  Id(u32),
  /// The monitor on this connector, such as `DP-1`.
  Name(String),
  /// The first monitor whose description starts with this text.
  Description(String),
}

impl MonitorSelector {
  /// Picks the monitor on this connector, as [`MonitorSelector::Name`].
  pub fn name(name: impl Into<String>) -> Self {
    Self::Name(name.into())
  }
}

impl From<&Monitor> for MonitorSelector {
  /// Picks the monitor by its connector name.
  fn from(monitor: &Monitor) -> Self {
    Self::name(&monitor.name)
  }
}

impl From<Direction> for MonitorSelector {
  fn from(direction: Direction) -> Self {
    Self::Direction(direction)
  }
}

impl ToLua for MonitorSelector {
  fn to_lua(&self) -> String {
    match self {
      Self::Current => "current".to_lua(),
      Self::Direction(direction) => direction.to_lua(),
      Self::Relative(offset) => format!("{offset:+}").to_lua(),
      Self::Id(id) => id.to_string().to_lua(),
      Self::Name(name) => name.to_lua(),
      Self::Description(description) => format!("desc:{description}").to_lua(),
    }
  }
}
