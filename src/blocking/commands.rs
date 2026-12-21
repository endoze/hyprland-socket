//! One method per command.

use super::Socket;
use crate::command::{self, NotifyIcon, OutputBackend};
use crate::{Color, Result};
use std::time::Duration;

impl Socket {
  /// Reloads the config. Succeeds even if the config has errors.
  pub fn reload(&self) -> Result<()> {
    self.send(&command::Reload::new())
  }

  /// Reloads the config after dropping all of Hyprland's config state.
  pub fn reload_full_reset(&self) -> Result<()> {
    self.send(&command::Reload::full_reset())
  }

  /// Reloads the shaders.
  pub fn reload_shaders(&self) -> Result<()> {
    self.send(&command::ReloadShaders::new())
  }

  /// Reloads the shaders, preferring the files in `dir`, whose path must not
  /// hold whitespace.
  pub fn reload_shaders_from(&self, dir: &str) -> Result<()> {
    self.send(&command::ReloadShaders::from_dir(dir)?)
  }

  /// Shows a notification in Hyprland's overlay. To choose its colour or font
  /// size, send a [`Notify`](command::Notify).
  pub fn notify(&self, icon: NotifyIcon, duration: Duration, message: &str) -> Result<()> {
    self.send(&command::Notify::new(icon, duration, message))
  }

  /// Dismisses every notification in Hyprland's overlay.
  pub fn dismiss_notifications(&self) -> Result<()> {
    self.send(&command::DismissNotify::all())
  }

  /// Dismisses the `count` oldest notifications in Hyprland's overlay.
  pub fn dismiss_oldest_notifications(&self, count: u32) -> Result<()> {
    self.send(&command::DismissNotify::oldest(count))
  }

  /// Shows `message` in the config error banner, with a border in `color`.
  pub fn set_error(&self, color: Color, message: &str) -> Result<()> {
    self.send(&command::SetError::new(color, message))
  }

  /// Removes the config error banner.
  pub fn clear_error(&self) -> Result<()> {
    self.send(&command::SetError::clear())
  }

  /// Switches `device`'s keyboard layout. `device` can also be `main` or
  /// `all`. `layout` is an [`XkbLayout`](command::XkbLayout), or `next`,
  /// `prev`, or an index as text. Neither may be empty or hold whitespace.
  pub fn switch_xkb_layout(&self, device: &str, layout: impl Into<String>) -> Result<()> {
    self.send(&command::SwitchXkbLayout::new(device, layout)?)
  }

  /// Sets the cursor theme and size. An unknown theme is not an error.
  pub fn set_cursor(&self, theme: &str, size: u32) -> Result<()> {
    self.send(&command::SetCursor::new(theme, size))
  }

  /// Creates a virtual output, which Hyprland names if `name` is `None`. The
  /// name must not hold whitespace.
  pub fn create_output(&self, backend: OutputBackend, name: Option<&str>) -> Result<()> {
    let output = command::CreateOutput::new(backend);

    match name {
      Some(name) => self.send(&output.name(name)?),
      None => self.send(&output),
    }
  }

  /// Removes the virtual output called `name`.
  pub fn remove_output(&self, name: &str) -> Result<()> {
    self.send(&command::RemoveOutput::new(name)?)
  }

  /// Loads the plugin at `path`, which must be absolute and hold no
  /// whitespace. Blocks while Hyprland asks the user for permission.
  pub fn load_plugin(&self, path: &str) -> Result<()> {
    self.send(&command::LoadPlugin::new(path)?)
  }

  /// Unloads the plugin that was loaded from `path`.
  pub fn unload_plugin(&self, path: &str) -> Result<()> {
    self.send(&command::UnloadPlugin::new(path)?)
  }

  /// Makes the next window the user clicks be killed. Returns at once.
  pub fn start_kill_mode(&self) -> Result<()> {
    self.send(&command::Kill)
  }

  /// Runs Lua code in the compositor and discards its output. To read a value
  /// back, use [`Self::repl`].
  pub fn eval(&self, code: &str) -> Result<()> {
    self.send(&command::Eval::new(code))
  }

  /// Runs Lua code in the compositor and returns what it prints and returns.
  /// A Lua error comes back as text too, as [`Repl`](command::Repl) explains.
  /// To have errors reported as errors, use [`Self::eval`].
  pub fn repl(&self, code: &str) -> Result<String> {
    self.send(&command::Repl::new(code))
  }
}
