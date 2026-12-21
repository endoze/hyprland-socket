//! The tokio client: the same thin shell as the blocking one, without tying up
//! a thread while it waits.
//!
//! [`AsyncSocket`]'s methods for single queries and commands come from
//! `crate::methods`, on top of [`AsyncSocket::send`].

mod batch;
mod connect;
mod dispatch;
mod events;
mod lines;
mod log;

pub use events::EventStream;
pub use log::LogStream;

use crate::instance::{self, COMMAND_SOCKET, EVENT_SOCKET, Instance, InstanceRoots};
use crate::{Request, Result};
use connect::connect;
use std::path::PathBuf;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

/// Handle to one instance's sockets, for programs that run on tokio. Each call
/// opens a fresh connection, so an `AsyncSocket` is cheap to clone and share.
///
/// Its methods must run on a tokio runtime with I/O and time enabled, as
/// `#[tokio::main]` provides. Dropping a call before it finishes closes its
/// connection, but Hyprland may still carry out a request it has already
/// received.
///
/// The methods set no time limit. Wrap a call in [`tokio::time::timeout`] to
/// give up on it:
///
/// ```no_run
/// use hyprland_socket::AsyncSocket;
/// use std::time::Duration;
/// use tokio::time::timeout;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// let socket = AsyncSocket::from_env()?;
/// let workspace = timeout(Duration::from_secs(5), socket.active_workspace()).await??;
/// println!("on workspace {}", workspace.address);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AsyncSocket {
  dir: PathBuf,
}

impl AsyncSocket {
  /// Reaches the instance named by `HYPRLAND_INSTANCE_SIGNATURE`, which is
  /// set in every process Hyprland starts. Fails with
  /// [`Error::NoInstance`](crate::Error::NoInstance) if it is unset or names
  /// an instance that is not there.
  pub fn from_env() -> Result<Self> {
    instance::dir_from_env().map(Self::new)
  }

  /// Reaches the instance called `signature`, without needing the session's
  /// environment. Fails with
  /// [`Error::NoInstance`](crate::Error::NoInstance) if it is not there.
  pub fn from_signature(signature: &str) -> Result<Self> {
    InstanceRoots::from_env().find(signature).map(Self::new)
  }

  /// Reaches an instance from [`Instance::list`].
  pub fn from_instance(instance: &Instance) -> Self {
    Self::new(instance.dir())
  }

  /// Uses the instance whose sockets live in `dir`, which can be any directory
  /// and is not checked, not even for who owns it.
  pub fn new(dir: impl Into<PathBuf>) -> Self {
    Self { dir: dir.into() }
  }

  /// Sends `request` and decodes Hyprland's reply. Fails with
  /// [`Error::NoInstance`](crate::Error::NoInstance) if Hyprland has crashed.
  ///
  /// ```no_run
  /// use hyprland_socket::{AsyncSocket, query};
  ///
  /// # async fn example() -> hyprland_socket::Result<()> {
  /// let workspaces = AsyncSocket::from_env()?.send(&query::Workspaces).await?;
  /// # Ok(())
  /// # }
  /// ```
  pub async fn send<R: Request + ?Sized>(&self, request: &R) -> Result<R::Reply> {
    let mut reply = Vec::new();

    self
      .open_request(&request.encode())
      .await?
      .read_to_end(&mut reply)
      .await?;

    request.decode(&String::from_utf8_lossy(&reply))
  }

  /// Writes `request` to a new command socket connection and returns it with
  /// the reply still to be read.
  async fn open_request(&self, request: &str) -> Result<UnixStream> {
    let mut stream = self.connect(COMMAND_SOCKET).await?;

    stream.write_all(request.as_bytes()).await?;

    Ok(stream)
  }

  /// Opens a new event socket connection.
  async fn open_events(&self) -> Result<UnixStream> {
    self.connect(EVENT_SOCKET).await
  }

  /// Connects to the instance's socket called `name`.
  async fn connect(&self, name: &str) -> Result<UnixStream> {
    connect(&self.dir.join(name))
      .await
      .map_err(|err| instance::connect_error(&self.dir, err))
  }
}
