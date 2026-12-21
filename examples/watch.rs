//! Prints the current workspaces and monitors, then every event as it arrives,
//! using the blocking client.
//!
//! Run inside a Hyprland session: `cargo run --example watch`.

use hyprland_socket::Socket;

/// Entry point.
fn main() -> hyprland_socket::Result<()> {
  let socket = Socket::from_env()?;

  println!("active: {:?}", socket.active_workspace()?);

  for workspace in socket.workspaces()? {
    println!("workspace: {workspace:?}");
  }

  for monitor in socket.monitors()? {
    println!("monitor: {monitor:?}");
  }

  for event in socket.events()? {
    println!("{:?}", event?);
  }

  Ok(())
}
