//! Dispatchers that act on a workspace (`hl.dsp.workspace`). To show one, use
//! [`FocusWorkspace`](super::FocusWorkspace).

use super::lua::Call;
use super::macros::dispatchers;
use super::{Dispatch, MonitorSelector, WorkspaceAddress, WorkspaceSelector};

dispatchers! {
  /// Changes a workspace's display name, but not its address. Refused if there
  /// is no such workspace. Does nothing to a special workspace, but still
  /// succeeds.
  Rename(workspace: WorkspaceAddress) = "hl.dsp.workspace.rename" {
    /// The new name. Without it the name becomes empty.
    name: String,
  }

  /// Moves a workspace to a monitor. Refused if either does not exist.
  Move(monitor: MonitorSelector) = "hl.dsp.workspace.move" {
    /// The workspace to move, instead of the current one.
    workspace: WorkspaceSelector,
  }

  /// Swaps the workspaces two monitors show. Refused if either monitor does
  /// not exist.
  SwapMonitors(monitor1: MonitorSelector, monitor2: MonitorSelector)
    = "hl.dsp.workspace.swap_monitors" {}
}

/// Changes a numbered workspace's ID, and with it its address. Refused if there
/// is no such workspace or the new ID is taken.
///
/// Renders `hl.dsp.workspace.change_id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeId {
  from: u32,
  to: u32,
}

impl ChangeId {
  /// Changes the ID of workspace `from` to `to`, which is at least 1.
  pub fn new(from: u32, to: u32) -> Self {
    Self { from, to }
  }
}

impl From<ChangeId> for Dispatch {
  fn from(dispatcher: ChangeId) -> Self {
    Self::call(
      Call::new("hl.dsp.workspace.change_id")
        .field("workspace", &dispatcher.from.to_string())
        .field("id", &dispatcher.to),
    )
  }
}

/// Opens a special workspace on the focused monitor, or closes it if it is open
/// there. Creates it if needed.
///
/// Renders `hl.dsp.workspace.toggle_special`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToggleSpecial {
  name: Option<String>,
}

impl ToggleSpecial {
  /// Toggles the special workspace that has no name of its own.
  pub fn new() -> Self {
    Self::default()
  }

  /// Toggles the special workspace called `name`, given with or without the
  /// `special:` prefix of its address.
  #[must_use]
  pub fn name(mut self, name: impl Into<String>) -> Self {
    let name = name.into();
    self.name = Some(match name.strip_prefix("special:") {
      Some(bare) => bare.to_owned(),
      None => name,
    });

    self
  }
}

impl From<ToggleSpecial> for Dispatch {
  fn from(dispatcher: ToggleSpecial) -> Self {
    let call = Call::new("hl.dsp.workspace.toggle_special");

    Self::call(match &dispatcher.name {
      Some(name) => call.arg(name),
      None => call,
    })
  }
}
