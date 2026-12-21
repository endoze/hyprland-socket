//! Focuses the workspace given as an argument, using the blocking client.
//! Hyprland 0.57 needs a Lua config for this.
//!
//! Run inside a Hyprland session: `cargo run --example focus -- 2`.

use hyprland_socket::Socket;
use hyprland_socket::dispatch::{FocusWorkspace, WorkspaceSelector};

/// Entry point.
fn main() -> hyprland_socket::Result<()> {
  let Some(address) = std::env::args().nth(1) else {
    eprintln!("usage: focus <workspace address>");
    std::process::exit(2);
  };

  Socket::from_env()?.dispatch(FocusWorkspace::new(WorkspaceSelector::address(address)))
}
