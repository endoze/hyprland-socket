//! The blocking client: a thin shell that finds an instance's sockets and
//! moves bytes over them.
//!
//! [`Socket`]'s convenience methods sit in one file per kind of request, on
//! top of [`Socket::send`].

mod batch;
mod commands;
mod deadline;
mod dispatch;
mod events;
mod lines;
mod log;
mod queries;

pub use events::Events;
pub use log::LogLines;

use crate::instance::{self, COMMAND_SOCKET, EVENT_SOCKET, Instance, InstanceRoots};
use crate::{Raw, Request, Result};
use deadline::DeadlineStream;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Handle to one instance's sockets. Each call opens a fresh connection, so a
/// `Socket` is cheap to clone and share.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Socket {
  dir: PathBuf,
  timeout: Option<Duration>,
}

impl Socket {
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
    Self {
      dir: dir.into(),
      timeout: None,
    }
  }

  /// Gives up on a request that takes longer than `timeout`, from connecting
  /// to the end of the reply, with an [`Error::Io`](crate::Error::Io) of kind
  /// [`TimedOut`](std::io::ErrorKind::TimedOut). Hyprland may still carry out a
  /// request that it received. Without this a request waits for as long as
  /// Hyprland takes. Followed events and log lines are not limited.
  ///
  /// ```no_run
  /// use hyprland_socket::Socket;
  /// use std::time::Duration;
  ///
  /// let socket = Socket::from_env()?.timeout(Duration::from_secs(5));
  /// println!("on workspace {}", socket.active_workspace()?.address);
  /// # Ok::<(), hyprland_socket::Error>(())
  /// ```
  #[must_use]
  pub fn timeout(mut self, timeout: Duration) -> Self {
    self.timeout = Some(timeout);

    self
  }

  /// Sends `request` and decodes Hyprland's reply. Fails with
  /// [`Error::NoInstance`](crate::Error::NoInstance) if Hyprland has crashed.
  ///
  /// ```no_run
  /// use hyprland_socket::{Socket, query};
  ///
  /// let workspaces = Socket::from_env()?.send(&query::Workspaces)?;
  /// # Ok::<(), hyprland_socket::Error>(())
  /// ```
  pub fn send<R: Request + ?Sized>(&self, request: &R) -> Result<R::Reply> {
    let text = request.encode();
    let deadline = self
      .timeout
      .and_then(|timeout| Instant::now().checked_add(timeout));
    let mut reply = Vec::new();

    match deadline {
      Some(deadline) => {
        let mut stream = DeadlineStream::connect(&self.dir.join(COMMAND_SOCKET), deadline)
          .map_err(|err| instance::connect_error(&self.dir, err))?;

        stream.write_all(text.as_bytes())?;
        stream.read_to_end(&mut reply)?;
      }
      None => {
        self.open_request(&text)?.read_to_end(&mut reply)?;
      }
    }

    request.decode(&String::from_utf8_lossy(&reply))
  }

  /// Sends any text, such as `j/workspaces` or `dispatch workspace 2`, and
  /// returns Hyprland's reply unchanged, apart from replacing invalid UTF-8.
  pub fn request(&self, request: &str) -> Result<String> {
    self.send(&Raw::new(request))
  }

  /// Writes `request` to a new command socket connection and returns it with
  /// the reply still to be read.
  fn open_request(&self, request: &str) -> Result<UnixStream> {
    let mut stream = self.connect(COMMAND_SOCKET)?;

    stream.write_all(request.as_bytes())?;

    Ok(stream)
  }

  /// Opens a new event socket connection.
  fn open_events(&self) -> Result<UnixStream> {
    self.connect(EVENT_SOCKET)
  }

  /// Connects to the instance's socket called `name`.
  fn connect(&self, name: &str) -> Result<UnixStream> {
    UnixStream::connect(self.dir.join(name)).map_err(|err| instance::connect_error(&self.dir, err))
  }
}
