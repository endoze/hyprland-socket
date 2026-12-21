//! What a request is: a value that encodes itself as the text Hyprland
//! expects and decodes Hyprland's reply.

use crate::{Error, Result};
use serde::de::DeserializeOwned;

/// A message for the command socket.
///
/// Implementations are pure: a client writes [`Request::encode`]'s text to
/// the socket and hands the whole reply to [`Request::decode`].
///
/// ```
/// use hyprland_socket::{Request, Result};
///
/// /// Asks for the splash text.
/// struct Splash;
///
/// impl Request for Splash {
///   type Reply = String;
///
///   fn encode(&self) -> String {
///     "splash".to_owned()
///   }
///
///   fn decode(&self, reply: &str) -> Result<String> {
///     Ok(reply.trim_end().to_owned())
///   }
/// }
///
/// assert_eq!(Splash.decode("Hello\n")?, "Hello");
/// # Ok::<(), hyprland_socket::Error>(())
/// ```
pub trait Request {
  /// What a successful reply decodes to.
  type Reply;

  /// The exact text to send, including any flags such as `j/`.
  fn encode(&self) -> String;

  /// Reads Hyprland's reply. Fails with [`Error::Decode`] when the reply has
  /// an unexpected shape, or [`Error::Rejected`] when it is a refusal.
  fn decode(&self, reply: &str) -> Result<Self::Reply>;
}

/// A borrowed request is sent like the request itself.
impl<R: Request + ?Sized> Request for &R {
  type Reply = R::Reply;

  fn encode(&self) -> String {
    (**self).encode()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    (**self).decode(reply)
  }
}

/// A boxed request is sent like the request itself.
impl<R: Request + ?Sized> Request for Box<R> {
  type Reply = R::Reply;

  fn encode(&self) -> String {
    (**self).encode()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    (**self).decode(reply)
  }
}

/// Any request, sent as written, whose reply is returned unchanged. Covers
/// requests this crate does not type.
///
/// ```
/// use hyprland_socket::{Raw, Request};
///
/// assert_eq!(Raw::new("j/workspaces").encode(), "j/workspaces");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raw {
  text: String,
}

impl Raw {
  /// Wraps the text to send, flags included.
  pub fn new(text: impl Into<String>) -> Self {
    Self { text: text.into() }
  }
}

impl Request for Raw {
  type Reply = String;

  fn encode(&self) -> String {
    self.text.clone()
  }

  fn decode(&self, reply: &str) -> Result<String> {
    Ok(reply.to_owned())
  }
}

/// Decodes the JSON `reply` to `request`.
pub(crate) fn decode_json<T: DeserializeOwned>(request: &impl Request, reply: &str) -> Result<T> {
  serde_json::from_str(reply).map_err(|source| Error::Decode {
    request: request.encode(),
    reply: reply.to_owned(),
    source: source.into(),
  })
}

/// Accepts `ok` as the reply to `command`, and treats anything else as a
/// refusal.
pub(crate) fn decode_ok(command: &impl Request<Reply = ()>, reply: &str) -> Result<()> {
  if reply.trim() == "ok" {
    Ok(())
  } else {
    Err(Error::Rejected {
      command: command.encode(),
      reply: reply.to_owned(),
    })
  }
}

/// Returns `request` if Hyprland, which ends an argument at a space, would
/// read `argument` whole.
pub(crate) fn check_argument<R: Request>(request: R, argument: &str) -> Result<R> {
  if argument.is_empty() || argument.contains(char::is_whitespace) {
    Err(Error::InvalidRequest {
      request: request.encode(),
      reason: "the argument must not be empty or hold whitespace",
    })
  } else {
    Ok(request)
  }
}
