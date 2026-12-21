//! Typed replies to queries. Fields Hyprland adds later are ignored.

mod client;
mod device;
mod monitor;
mod status;
mod workspace;

pub use client::Client;
pub use device::{Devices, Keyboard};
pub use monitor::Monitor;
pub use status::Status;
pub use workspace::{Workspace, WorkspaceRef};
