//! Everything that can go wrong when talking to Hyprland.

use std::error::Error as StdError;

/// Errors from talking to Hyprland.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
  /// No instance to talk to, because it cannot be found or nothing listens on
  /// its sockets, as after a crash. `signature` is the one that was looked for,
  /// or `None` if `HYPRLAND_INSTANCE_SIGNATURE` was needed but is not set.
  #[error("{}", no_instance(signature.as_deref()))]
  NoInstance {
    /// Signature of the missing instance, which is the name of its directory.
    signature: Option<String>,
  },
  /// Connecting to, writing to, or reading from a socket failed.
  #[error("Hyprland socket I/O failed: {0}")]
  Io(#[from] std::io::Error),
  /// A reply did not have the expected shape. The message shows the start
  /// of the reply, and `reply` holds all of it.
  #[error(
    "cannot decode Hyprland's reply to `{request}`: {source} (reply: {:?})",
    excerpt(reply)
  )]
  Decode {
    /// The request as sent.
    request: String,
    /// Hyprland's reply, unchanged.
    reply: String,
    /// Why the reply could not be read.
    source: Box<dyn StdError + Send + Sync>,
  },
  /// A request that Hyprland would misread, so it was not sent.
  #[error("cannot send `{request}`: {reason}")]
  InvalidRequest {
    /// The request that was refused.
    request: String,
    /// What is wrong with it.
    reason: &'static str,
  },
  /// Hyprland refused a command.
  #[error("Hyprland rejected `{command}`: {reply}")]
  Rejected {
    /// The command as sent.
    command: String,
    /// Hyprland's reply, unchanged.
    reply: String,
  },
}

/// Result type for this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Message for [`Error::NoInstance`].
fn no_instance(signature: Option<&str>) -> String {
  signature.map_or_else(
    || "HYPRLAND_INSTANCE_SIGNATURE is not set".to_owned(),
    |signature| format!("no Hyprland instance `{signature}` is running"),
  )
}

/// The first 200 characters of `reply`.
fn excerpt(reply: &str) -> &str {
  reply
    .char_indices()
    .nth(200)
    .map_or(reply, |(end, _)| &reply[..end])
}
