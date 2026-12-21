//! Client for the IPC sockets of the Hyprland Wayland compositor.
//!
//! [`Socket`] is the blocking client. It sends requests to an instance's
//! command socket and follows its event socket:
//!
#![cfg_attr(feature = "blocking", doc = "```no_run")]
#![cfg_attr(not(feature = "blocking"), doc = "```ignore")]
//! use hyprland_socket::Socket;
//!
//! let socket = Socket::from_env()?;
//! println!("on workspace {}", socket.active_workspace()?.address);
//!
//! for event in socket.events()? {
//!   println!("{:?}", event?);
//! }
//! # Ok::<(), hyprland_socket::Error>(())
//! ```
//!
//! Workspaces are identified by address, a string such as `2` or
//! `special:discord`. Hyprland before 0.57 sends only a number, which is read
//! as the address.
//!
//! # Without a client
//!
//! Every request is a value implementing [`Request`]: it encodes itself as the
//! text Hyprland expects and decodes the reply. Those, [`Event::parse`] and
//! [`LineSplitter`] do no I/O. With default features off they are all that is
//! built, for use with I/O of your own.

#[cfg(feature = "blocking")]
pub mod blocking;
pub mod command;
pub mod dispatch;
mod error;
mod event;
#[cfg(feature = "blocking")]
mod instance;
mod lines;
pub mod query;
mod reply;
mod request;

#[cfg(feature = "blocking")]
pub use blocking::{Events, Socket};
pub use error::{Error, Result};
pub use event::{Event, EventWorkspace};
#[cfg(feature = "blocking")]
pub use instance::{Instance, InstanceRoots};
pub use lines::LineSplitter;
pub use reply::{Client, Devices, Keyboard, Monitor, Status, Workspace, WorkspaceRef};
pub use request::{Raw, Request};
