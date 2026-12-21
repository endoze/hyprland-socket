//! Windows.

use super::WorkspaceRef;
use serde::Deserialize;

/// A window as listed by [`Clients`](crate::query::Clients).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct Client {
  /// Window address in `0x` hex form, as in window events.
  pub address: String,
  /// The workspace holding the window.
  pub workspace: WorkspaceRef,
  /// Window class (Wayland app ID).
  #[serde(default)]
  pub class: String,
  /// Window title.
  #[serde(default)]
  pub title: String,
  /// Owning process ID, or -1 when unknown.
  #[serde(default)]
  pub pid: i64,
}
