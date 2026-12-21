//! Prints the current workspaces and monitors, then every event as it arrives,
//! using the tokio client.
//!
//! Run inside a Hyprland session:
//! `cargo run --features tokio --example watch_tokio`.

use futures_util::StreamExt;
use hyprland_socket::AsyncSocket;

/// Entry point.
#[tokio::main(flavor = "current_thread")]
async fn main() -> hyprland_socket::Result<()> {
  let socket = AsyncSocket::from_env()?;

  println!("active: {:?}", socket.active_workspace().await?);

  for workspace in socket.workspaces().await? {
    println!("workspace: {workspace:?}");
  }

  for monitor in socket.monitors().await? {
    println!("monitor: {monitor:?}");
  }

  let mut events = socket.events().await?;

  while let Some(event) = events.next().await {
    println!("{:?}", event?);
  }

  Ok(())
}
