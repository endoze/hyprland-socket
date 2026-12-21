//! Client for the IPC sockets of the Hyprland Wayland compositor, covering
//! everything Hyprland 0.57 answers and sends.
//!
//! [`Socket`] is the blocking client. It sends requests to an instance's
//! command socket and follows its event socket:
//!
#![cfg_attr(feature = "blocking", doc = "```no_run")]
#![cfg_attr(not(feature = "blocking"), doc = "```ignore")]
//! use hyprland_socket::Socket;
//! use hyprland_socket::dispatch::{FocusWorkspace, WorkspaceSelector};
//!
//! let socket = Socket::from_env()?;
//! println!("on workspace {}", socket.active_workspace()?.address);
//! socket.dispatch(FocusWorkspace::new(WorkspaceSelector::address("2")))?;
//!
//! for event in socket.events()? {
//!   println!("{:?}", event?);
//! }
//! # Ok::<(), hyprland_socket::Error>(())
//! ```
//!
//! # What it can send and read
//!
//! - [`query`]: questions about the instance, such as its windows or a config
//!   option. Each has a typed reply.
//! - [`command`]: changes to the instance, such as reloading the config or
//!   showing a notification.
//! - [`dispatch`]: the command that runs a dispatcher, such as focusing a
//!   workspace, and a type for each dispatcher. Hyprland 0.57 needs a Lua
//!   config for these.
//! - [`Batch`]: several requests sent at once, with a reply for each.
//! - [`Event`]: what the event socket reports.
//! - [`log`]: Hyprland's log, its recent part or new lines as they come.
//!
//! [`Socket`] has a method for each query and command. [`Raw`] sends any text
//! this crate has no type for.
//!
//! # Workspaces and windows
//!
//! Workspaces are identified by address, a string such as `2` or
//! `special:discord`. Hyprland before 0.57 sends only a number, which is read
//! as the address. Windows have an address too, such as `0x5581c0a10040`,
//! which reads the same in replies and events. [`WindowSelector`] picks one by
//! its address, class, title and more.
//!
//! # Errors
//!
//! A command Hyprland refuses is [`Error::Rejected`], and a reply that cannot
//! be read is [`Error::Decode`]. Both keep Hyprland's text. A request Hyprland
//! would misread is [`Error::InvalidRequest`] and is never sent. An event that
//! cannot be read is [`Event::Unknown`], not an error.
//!
//! # Without a client
//!
//! Every request is a value implementing [`Request`]: it encodes itself as the
//! text Hyprland expects and decodes the reply. Those, [`Event::parse`],
//! [`log::NewLines`] and [`LineSplitter`] do no I/O. With default features off
//! they are all that is built, for use with I/O of your own.

mod batch;
#[cfg(feature = "blocking")]
pub mod blocking;
mod color;
pub mod command;
pub mod dispatch;
mod error;
mod event;
#[cfg(feature = "blocking")]
mod instance;
mod lines;
pub mod log;
pub mod query;
mod reply;
mod request;
mod window_selector;

pub use batch::{Batch, RequestList};
#[cfg(feature = "blocking")]
pub use blocking::{Events, LogLines, Socket};
pub use color::Color;
pub use error::{Error, Result};
pub use event::{Event, EventWorkspace, ScreencastSource};
#[cfg(feature = "blocking")]
pub use instance::{Instance, InstanceRoots};
pub use lines::LineSplitter;
pub use reply::{
  Animation, Animations, Bezier, Bind, Client, ConfigOption, ConfigProvider, CursorPosition,
  Decoration, Devices, Edges, FullscreenMode, GlobalShortcut, HardwareDetails, InputDevice,
  Keyboard, Layer, Monitor, MonitorLayers, Mouse, OptionChoice, OptionDescription, OptionValue,
  Plugin, PropertyValue, Status, Tablet, Version, Workspace, WorkspaceKind, WorkspaceRef,
  WorkspaceRule,
};
pub use request::{Raw, Request};
pub use window_selector::WindowSelector;
