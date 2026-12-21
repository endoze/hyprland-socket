//! One method per query.

use super::Socket;
use crate::{Client, Devices, Monitor, Result, Status, Workspace, query};

impl Socket {
  /// Lists every workspace.
  pub fn workspaces(&self) -> Result<Vec<Workspace>> {
    self.send(&query::Workspaces)
  }

  /// Returns the focused workspace.
  pub fn active_workspace(&self) -> Result<Workspace> {
    self.send(&query::ActiveWorkspace)
  }

  /// Lists the enabled monitors.
  pub fn monitors(&self) -> Result<Vec<Monitor>> {
    self.send(&query::Monitors)
  }

  /// Lists every mapped window.
  pub fn clients(&self) -> Result<Vec<Client>> {
    self.send(&query::Clients)
  }

  /// Lists the input devices.
  pub fn devices(&self) -> Result<Devices> {
    self.send(&query::Devices)
  }

  /// Returns the compositor's status. Hyprland before 0.57 has no such
  /// request, and this returns [`Error::Decode`](crate::Error::Decode).
  pub fn status(&self) -> Result<Status> {
    self.send(&query::Status)
  }
}
