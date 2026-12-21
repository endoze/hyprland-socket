//! Finding running instances and their sockets on disk. Shared by every
//! client, and the only code that reads the environment.

use crate::{Error, Result};
use rustix::process::geteuid;
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// File name of the command socket in an instance's directory.
pub(crate) const COMMAND_SOCKET: &str = ".socket.sock";

/// File name of the event socket in an instance's directory.
pub(crate) const EVENT_SOCKET: &str = ".socket2.sock";

/// Names the instance that started the current process.
const SIGNATURE_VARIABLE: &str = "HYPRLAND_INSTANCE_SIGNATURE";

/// Where Hyprland before 0.40 keeps its instances.
const OLD_ROOT: &str = "/tmp/hypr";

/// One running Hyprland compositor.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Instance {
  /// Instance signature, as in `HYPRLAND_INSTANCE_SIGNATURE`.
  pub signature: String,
  /// Hyprland's process ID.
  pub pid: u32,
  /// Name of its Wayland socket, such as `wayland-1`.
  pub wayland_socket: String,
  dir: PathBuf,
}

impl Instance {
  /// Lists the running instances under [`InstanceRoots::from_env`], oldest
  /// first. Empty when Hyprland is not running.
  pub fn list() -> Result<Vec<Self>> {
    InstanceRoots::from_env().instances()
  }

  /// The directory holding the instance's sockets.
  pub fn dir(&self) -> &Path {
    &self.dir
  }

  /// Seconds since the Unix epoch when Hyprland started, taken from the
  /// signature's `commit_time_random` form.
  fn started(&self) -> Option<u64> {
    self.signature.split('_').nth(1)?.parse().ok()
  }

  /// Whether the process is still there. Hyprland leaves its files behind
  /// when it crashes. Without a `/proc` to ask, every instance counts as
  /// running.
  fn is_running(&self) -> bool {
    let proc = Path::new("/proc");

    !proc.join("self").exists() || proc.join(self.pid.to_string()).exists()
  }
}

/// The directories that hold instance directories, in the order they are
/// searched.
///
/// Any user can create a directory under `/tmp/hypr`, so an instance directory
/// that the current user does not own is skipped. To reach one anyway, pass it
/// to a client's `new`, such as `Socket::new`, which takes any directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstanceRoots {
  paths: Vec<PathBuf>,
}

impl InstanceRoots {
  /// Searches `paths`, first match first.
  pub fn new<P: Into<PathBuf>>(paths: impl IntoIterator<Item = P>) -> Self {
    Self {
      paths: paths.into_iter().map(Into::into).collect(),
    }
  }

  /// Searches where Hyprland itself puts instances: `$XDG_RUNTIME_DIR/hypr`,
  /// or `/run/user/<uid>/hypr` when that variable is unset, and then
  /// `/tmp/hypr` for Hyprland before 0.40.
  pub fn from_env() -> Self {
    let runtime_dir = env::var_os("XDG_RUNTIME_DIR")
      .filter(|dir| !dir.is_empty())
      .map(PathBuf::from)
      .unwrap_or_else(|| PathBuf::from(format!("/run/user/{}", geteuid().as_raw())));

    Self::new([runtime_dir.join("hypr"), PathBuf::from(OLD_ROOT)])
  }

  /// The directories searched, in order.
  pub fn paths(&self) -> &[PathBuf] {
    &self.paths
  }

  /// Returns the socket directory of the instance called `signature`. Fails
  /// with [`Error::NoInstance`] if no root holds one that the current user
  /// owns and that has a command socket. The instance may have crashed, which
  /// shows only when connecting to it.
  pub fn find(&self, signature: &str) -> Result<PathBuf> {
    self
      .paths
      .iter()
      .map(|root| root.join(signature))
      .find(|dir| is_own(dir) && dir.join(COMMAND_SOCKET).exists())
      .ok_or_else(|| Error::NoInstance {
        signature: Some(signature.to_owned()),
      })
  }

  /// Lists the running instances, oldest first. Roots that cannot be opened,
  /// directories the current user does not own and directories without a
  /// readable lock file are skipped.
  pub fn instances(&self) -> Result<Vec<Instance>> {
    let mut instances = Vec::new();

    for root in &self.paths {
      for signature in signatures(root)? {
        instances.extend(read_instance(root, signature));
      }
    }

    instances.retain(Instance::is_running);
    instances.sort_by(|a, b| (a.started(), &a.signature).cmp(&(b.started(), &b.signature)));
    // `/tmp/hypr` may be a link to the runtime directory, which lists each instance twice.
    instances.dedup_by(|a, b| a.signature == b.signature);

    Ok(instances)
  }
}

/// The socket directory of the instance named by the environment. Fails with
/// [`Error::NoInstance`] if none is named or it cannot be found.
pub(crate) fn dir_from_env() -> Result<PathBuf> {
  let signature = env::var_os(SIGNATURE_VARIABLE).ok_or(Error::NoInstance { signature: None })?;

  InstanceRoots::from_env().find(&signature.to_string_lossy())
}

/// The error for a failed connection to one of the sockets in `dir`. Nothing
/// listens on a socket that refuses, as after a crash, so that is
/// [`Error::NoInstance`].
pub(crate) fn connect_error(dir: &Path, err: io::Error) -> Error {
  if err.kind() != ErrorKind::ConnectionRefused {
    return err.into();
  }

  let signature = dir.file_name().unwrap_or(dir.as_os_str());

  Error::NoInstance {
    signature: Some(signature.to_string_lossy().into_owned()),
  }
}

/// Whether the current user owns `dir` and, if it is a link, the link too.
/// Whoever owns a link can point it elsewhere after this check.
fn is_own(dir: &Path) -> bool {
  let uid = geteuid().as_raw();

  [fs::symlink_metadata(dir), fs::metadata(dir)]
    .into_iter()
    .all(|metadata| metadata.is_ok_and(|metadata| metadata.uid() == uid))
}

/// Names of the current user's directories in `root`, or none if `root` cannot
/// be opened.
fn signatures(root: &Path) -> io::Result<Vec<String>> {
  let Ok(entries) = fs::read_dir(root) else {
    return Ok(Vec::new());
  };

  let mut signatures = Vec::new();

  for entry in entries {
    let entry = entry?;
    let path = entry.path();

    if path.is_dir()
      && is_own(&path)
      && let Ok(name) = entry.file_name().into_string()
    {
      signatures.push(name);
    }
  }

  Ok(signatures)
}

/// Reads the instance called `signature` from its lock file, which Hyprland
/// before 0.40 keeps beside the instance's directory instead of inside it.
fn read_instance(root: &Path, signature: String) -> Option<Instance> {
  let dir = root.join(&signature);
  let lock = fs::read_to_string(dir.join("hyprland.lock"))
    .or_else(|_| fs::read_to_string(root.join(format!("{signature}.lock"))))
    .ok()?;
  let (pid, wayland_socket) = parse_lock(&lock)?;

  Some(Instance {
    signature,
    pid,
    wayland_socket,
    dir,
  })
}

/// Reads the process ID and Wayland socket, one per line, from a lock file.
fn parse_lock(lock: &str) -> Option<(u32, String)> {
  let mut lines = lock.lines();
  let pid = lines.next()?.trim().parse().ok()?;
  let wayland_socket = lines.next()?.trim().to_owned();

  Some((pid, wayland_socket))
}
