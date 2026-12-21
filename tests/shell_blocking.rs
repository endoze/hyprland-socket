//! The blocking client against a fake Hyprland, and against a real one when
//! `HYPRLAND_SOCKET_LIVE` is set.

mod shell;
mod support;

use hyprland_socket::Result;
use shell::{Follow, Wait};

/// The client that the shared tests in [`shell`] run against.
type Socket = hyprland_socket::Socket;

/// A blocking call has finished once it returns.
impl<T> Wait for Result<T> {
  type Output = Self;

  fn wait(self) -> Self {
    self
  }
}

impl<I: Iterator> Follow for I {
  type Item = I::Item;

  fn wait_next(&mut self) -> Option<I::Item> {
    self.next()
  }
}
