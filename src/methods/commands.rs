//! One method per command.

use crate::Color;
use crate::command::{self, NotifyIcon, OutputBackend};
use std::time::Duration;

client_methods! {
  /// Reloads the config. Succeeds even if the config has errors.
  fn reload() -> () {
    command::Reload::new()
  }

  /// Reloads the config after dropping all of Hyprland's config state.
  fn reload_full_reset() -> () {
    command::Reload::full_reset()
  }

  /// Reloads the shaders.
  fn reload_shaders() -> () {
    command::ReloadShaders::new()
  }

  /// Reloads the shaders, preferring the files in `dir`, whose path must not
  /// hold whitespace.
  fn reload_shaders_from(dir: &str) -> () {
    command::ReloadShaders::from_dir(dir)?
  }

  /// Shows a notification in Hyprland's overlay. To choose its colour or font
  /// size, send a [`Notify`](command::Notify).
  fn notify(icon: NotifyIcon, duration: Duration, message: &str) -> () {
    command::Notify::new(icon, duration, message)
  }

  /// Dismisses every notification in Hyprland's overlay.
  fn dismiss_notifications() -> () {
    command::DismissNotify::all()
  }

  /// Dismisses the `count` oldest notifications in Hyprland's overlay.
  fn dismiss_oldest_notifications(count: u32) -> () {
    command::DismissNotify::oldest(count)
  }

  /// Shows `message` in the config error banner, with a border in `color`.
  fn set_error(color: Color, message: &str) -> () {
    command::SetError::new(color, message)
  }

  /// Removes the config error banner.
  fn clear_error() -> () {
    command::SetError::clear()
  }

  /// Switches `device`'s keyboard layout. `device` can also be `main` or
  /// `all`. `layout` is an [`XkbLayout`](command::XkbLayout), or `next`,
  /// `prev`, or an index as text. Neither may be empty or hold whitespace.
  fn switch_xkb_layout(device: &str, layout: impl Into<String>) -> () {
    command::SwitchXkbLayout::new(device, layout)?
  }

  /// Sets the cursor theme and size. An unknown theme is not an error.
  fn set_cursor(theme: &str, size: u32) -> () {
    command::SetCursor::new(theme, size)
  }

  /// Creates a virtual output, which Hyprland names if `name` is `None`. The
  /// name must not hold whitespace.
  fn create_output(backend: OutputBackend, name: Option<&str>) -> () {
    let output = command::CreateOutput::new(backend);

    match name {
      Some(name) => output.name(name)?,
      None => output,
    }
  }

  /// Removes the virtual output called `name`.
  fn remove_output(name: &str) -> () {
    command::RemoveOutput::new(name)?
  }

  /// Loads the plugin at `path`, which must be absolute and hold no
  /// whitespace. Waits for as long as Hyprland asks the user for permission.
  fn load_plugin(path: &str) -> () {
    command::LoadPlugin::new(path)?
  }

  /// Unloads the plugin that was loaded from `path`.
  fn unload_plugin(path: &str) -> () {
    command::UnloadPlugin::new(path)?
  }

  /// Makes the next window the user clicks be killed. Returns at once.
  fn start_kill_mode() -> () {
    command::Kill
  }

  /// Runs Lua code in the compositor and discards its output. To read a value
  /// back, use [`Self::repl`].
  fn eval(code: &str) -> () {
    command::Eval::new(code)
  }

  /// Runs Lua code in the compositor and returns what it prints and returns.
  /// A Lua error comes back as text too, as [`Repl`](command::Repl) explains.
  /// To have errors reported as errors, use [`Self::eval`].
  fn repl(code: &str) -> String {
    command::Repl::new(code)
  }
}
