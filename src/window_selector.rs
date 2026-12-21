//! How requests name the window they are about.

use crate::Client;
use std::fmt;

/// Picks one window, for a dispatcher to act on or a query to ask about.
/// Displays as Hyprland's selector text, such as `address:0x5581c0a10040`.
///
/// Regular expressions are RE2 and must match the whole text.
///
/// ```
/// use hyprland_socket::WindowSelector;
///
/// let editor = WindowSelector::Class("org\\.example\\.editor".to_owned());
/// assert_eq!(editor.to_string(), "class:org\\.example\\.editor");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WindowSelector {
  /// The focused window.
  Active,
  /// The first floating window on the focused window's workspace.
  Floating,
  /// The first tiled window on the focused window's workspace.
  Tiled,
  /// The window with this address, such as [`Client::address`] or the one in
  /// an event. The `0x` prefix is required.
  Address(String),
  /// The first window whose class matches a regular expression.
  Class(String),
  /// The first window whose class matched a regular expression when it opened.
  InitialClass(String),
  /// The first window whose title matches a regular expression.
  Title(String),
  /// The first window whose title matched a regular expression when it opened.
  InitialTitle(String),
  /// The first window with a tag that matches a regular expression.
  Tag(String),
  /// The first window of the process with this ID.
  Pid(u32),
  /// The window with this [`Client::stable_id`].
  StableId(String),
}

impl WindowSelector {
  /// Picks the window with this address, as [`WindowSelector::Address`].
  pub fn address(address: impl Into<String>) -> Self {
    Self::Address(address.into())
  }
}

impl From<&Client> for WindowSelector {
  /// Picks the window by its address.
  fn from(client: &Client) -> Self {
    Self::address(&client.address)
  }
}

impl fmt::Display for WindowSelector {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Active => f.write_str("activewindow"),
      Self::Floating => f.write_str("floating"),
      Self::Tiled => f.write_str("tiled"),
      Self::Address(address) => write!(f, "address:{address}"),
      Self::Class(class) => write!(f, "class:{class}"),
      Self::InitialClass(class) => write!(f, "initialclass:{class}"),
      Self::Title(title) => write!(f, "title:{title}"),
      Self::InitialTitle(title) => write!(f, "initialtitle:{title}"),
      Self::Tag(tag) => write!(f, "tag:{tag}"),
      Self::Pid(pid) => write!(f, "pid:{pid}"),
      Self::StableId(id) => write!(f, "stableid:{id}"),
    }
  }
}
