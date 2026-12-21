//! Focuses the workspace given as an argument, using the tokio client.
//! Hyprland 0.57 needs a Lua config for this.
//!
//! Run inside a Hyprland session:
//! `cargo run --features tokio --example focus_tokio -- 2`.

use hyprland_socket::AsyncSocket;
use hyprland_socket::dispatch::{FocusWorkspace, WorkspaceSelector};

/// Entry point.
#[tokio::main(flavor = "current_thread")]
async fn main() -> hyprland_socket::Result<()> {
  let Some(address) = std::env::args().nth(1) else {
    eprintln!("usage: focus_tokio <workspace address>");
    std::process::exit(2);
  };

  AsyncSocket::from_env()?
    .dispatch(FocusWorkspace::new(WorkspaceSelector::address(address)))
    .await
}
