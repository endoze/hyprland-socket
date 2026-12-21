//! One method per query, and the ones for raw requests and the recent log.

use crate::log::RollingLog;
use crate::{
  Animations, Bind, Client, ConfigOption, CursorPosition, Decoration, Devices, GlobalShortcut,
  Monitor, MonitorLayers, OptionDescription, Plugin, PropertyValue, Raw, Status, Version,
  WindowSelector, Workspace, WorkspaceRule, query,
};
use std::collections::BTreeMap;

client_methods! {
  /// Lists every workspace.
  fn workspaces() -> Vec<Workspace> {
    query::Workspaces
  }

  /// Returns the focused workspace.
  fn active_workspace() -> Workspace {
    query::ActiveWorkspace
  }

  /// Lists the rules for workspaces.
  fn workspace_rules() -> Vec<WorkspaceRule> {
    query::WorkspaceRules
  }

  /// Lists the enabled monitors, without those that mirror another.
  fn monitors() -> Vec<Monitor> {
    query::Monitors
  }

  /// Lists every monitor, including disabled and mirroring ones.
  fn all_monitors() -> Vec<Monitor> {
    query::AllMonitors
  }

  /// Lists every mapped window.
  fn clients() -> Vec<Client> {
    query::Clients
  }

  /// Returns the focused window, or `None` when no window has focus.
  fn active_window() -> Option<Client> {
    query::ActiveWindow
  }

  /// Returns the layer surfaces of each enabled monitor, by monitor name.
  fn layers() -> BTreeMap<String, MonitorLayers> {
    query::Layers
  }

  /// Lists what is drawn around the first window matching `window`, or `None`
  /// when none does. The selector must not hold whitespace.
  fn decorations(window: impl Into<WindowSelector>) -> Option<Vec<Decoration>> {
    query::Decorations::new(window)?
  }

  /// Returns `property` of the first window matching `window`. Neither may hold
  /// whitespace. See [`query::WindowProperty::new`] for the property names.
  fn window_property(
    window: impl Into<WindowSelector>,
    property: &str,
  ) -> PropertyValue {
    query::WindowProperty::new(window, property)?
  }

  /// Lists the input devices.
  fn devices() -> Devices {
    query::Devices
  }

  /// Lists the loaded plugins.
  fn plugins() -> Vec<Plugin> {
    query::Plugins
  }

  /// Lists the key bindings.
  fn binds() -> Vec<Bind> {
    query::Binds
  }

  /// Lists the shortcuts applications have registered.
  fn global_shortcuts() -> Vec<GlobalShortcut> {
    query::GlobalShortcuts
  }

  /// Returns the active submap, or `None` in the default one.
  fn submap() -> Option<String> {
    query::Submap
  }

  /// Returns the cursor's position in layout coordinates.
  fn cursor_position() -> CursorPosition {
    query::CursorPosition
  }

  /// Returns the value of a config option, such as `general:border_size`.
  /// See [`query::ConfigOption::new`].
  fn config_option(option: &str) -> ConfigOption {
    query::ConfigOption::new(option)?
  }

  /// Describes every built-in config option.
  fn descriptions() -> Vec<OptionDescription> {
    query::Descriptions
  }

  /// Lists the errors in the config, one per line of Hyprland's message.
  fn config_errors() -> Vec<String> {
    query::ConfigErrors
  }

  /// Lists what the config uses that will go away, with the reasons.
  fn deprecated_config() -> Vec<String> {
    query::DeprecatedConfig
  }

  /// Returns the animations and their curves.
  fn animations() -> Animations {
    query::Animations
  }

  /// Returns the compositor's status. Hyprland before 0.57 has no such
  /// request, and this returns [`Error::Decode`](crate::Error::Decode).
  fn status() -> Status {
    query::Status
  }

  /// Returns Hyprland's version and build details.
  fn version() -> Version {
    query::Version
  }

  /// Returns whether the session is locked.
  fn locked() -> bool {
    query::Locked
  }

  /// Returns the splash text.
  fn splash() -> String {
    query::Splash
  }

  /// Returns a report about the instance and its host for people to read.
  /// See [`query::SystemInfo`].
  fn system_info() -> String {
    query::SystemInfo
  }

  /// Returns the end of Hyprland's log, about its last 4096 bytes.
  ///
  /// Hyprland's logging is off by default. Unless the user sets
  /// `debug:disable_logs` to false, this is at most what was logged early in
  /// startup.
  fn recent_log() -> String {
    RollingLog
  }

  /// Sends any text, such as `j/workspaces` or `dispatch workspace 2`, and
  /// returns Hyprland's reply unchanged, apart from replacing invalid UTF-8.
  fn request(request: &str) -> String {
    Raw::new(request)
  }
}
