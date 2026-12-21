//! One method per query.

use super::Socket;
use crate::{
  Animations, Bind, Client, ConfigOption, CursorPosition, Decoration, Devices, GlobalShortcut,
  Monitor, MonitorLayers, OptionDescription, Plugin, PropertyValue, Result, Status, Version,
  WindowSelector, Workspace, WorkspaceRule, query,
};
use std::collections::BTreeMap;

impl Socket {
  /// Lists every workspace.
  pub fn workspaces(&self) -> Result<Vec<Workspace>> {
    self.send(&query::Workspaces)
  }

  /// Returns the focused workspace.
  pub fn active_workspace(&self) -> Result<Workspace> {
    self.send(&query::ActiveWorkspace)
  }

  /// Lists the rules for workspaces.
  pub fn workspace_rules(&self) -> Result<Vec<WorkspaceRule>> {
    self.send(&query::WorkspaceRules)
  }

  /// Lists the enabled monitors, without those that mirror another.
  pub fn monitors(&self) -> Result<Vec<Monitor>> {
    self.send(&query::Monitors)
  }

  /// Lists every monitor, including disabled and mirroring ones.
  pub fn all_monitors(&self) -> Result<Vec<Monitor>> {
    self.send(&query::AllMonitors)
  }

  /// Lists every mapped window.
  pub fn clients(&self) -> Result<Vec<Client>> {
    self.send(&query::Clients)
  }

  /// Returns the focused window, or `None` when no window has focus.
  pub fn active_window(&self) -> Result<Option<Client>> {
    self.send(&query::ActiveWindow)
  }

  /// Returns the layer surfaces of each enabled monitor, by monitor name.
  pub fn layers(&self) -> Result<BTreeMap<String, MonitorLayers>> {
    self.send(&query::Layers)
  }

  /// Lists what is drawn around the first window matching `window`, or `None`
  /// when none does. The selector must not hold whitespace.
  pub fn decorations(&self, window: impl Into<WindowSelector>) -> Result<Option<Vec<Decoration>>> {
    self.send(&query::Decorations::new(window)?)
  }

  /// Returns `property` of the first window matching `window`. Neither may hold
  /// whitespace. See [`query::WindowProperty::new`] for the property names.
  pub fn window_property(
    &self,
    window: impl Into<WindowSelector>,
    property: &str,
  ) -> Result<PropertyValue> {
    self.send(&query::WindowProperty::new(window, property)?)
  }

  /// Lists the input devices.
  pub fn devices(&self) -> Result<Devices> {
    self.send(&query::Devices)
  }

  /// Lists the loaded plugins.
  pub fn plugins(&self) -> Result<Vec<Plugin>> {
    self.send(&query::Plugins)
  }

  /// Lists the key bindings.
  pub fn binds(&self) -> Result<Vec<Bind>> {
    self.send(&query::Binds)
  }

  /// Lists the shortcuts applications have registered.
  pub fn global_shortcuts(&self) -> Result<Vec<GlobalShortcut>> {
    self.send(&query::GlobalShortcuts)
  }

  /// Returns the active submap, or `None` in the default one.
  pub fn submap(&self) -> Result<Option<String>> {
    self.send(&query::Submap)
  }

  /// Returns the cursor's position in layout coordinates.
  pub fn cursor_position(&self) -> Result<CursorPosition> {
    self.send(&query::CursorPosition)
  }

  /// Returns the value of a config option, such as `general:border_size`.
  /// See [`query::ConfigOption::new`].
  pub fn config_option(&self, option: &str) -> Result<ConfigOption> {
    self.send(&query::ConfigOption::new(option)?)
  }

  /// Describes every built-in config option.
  pub fn descriptions(&self) -> Result<Vec<OptionDescription>> {
    self.send(&query::Descriptions)
  }

  /// Lists the errors in the config, one per line of Hyprland's message.
  pub fn config_errors(&self) -> Result<Vec<String>> {
    self.send(&query::ConfigErrors)
  }

  /// Lists what the config uses that will go away, with the reasons.
  pub fn deprecated_config(&self) -> Result<Vec<String>> {
    self.send(&query::DeprecatedConfig)
  }

  /// Returns the animations and their curves.
  pub fn animations(&self) -> Result<Animations> {
    self.send(&query::Animations)
  }

  /// Returns the compositor's status. Hyprland before 0.57 has no such
  /// request, and this returns [`Error::Decode`](crate::Error::Decode).
  pub fn status(&self) -> Result<Status> {
    self.send(&query::Status)
  }

  /// Returns Hyprland's version and build details.
  pub fn version(&self) -> Result<Version> {
    self.send(&query::Version)
  }

  /// Returns whether the session is locked.
  pub fn locked(&self) -> Result<bool> {
    self.send(&query::Locked)
  }

  /// Returns the splash text.
  pub fn splash(&self) -> Result<String> {
    self.send(&query::Splash)
  }

  /// Returns a report about the instance and its host for people to read.
  /// See [`query::SystemInfo`].
  pub fn system_info(&self) -> Result<String> {
    self.send(&query::SystemInfo)
  }
}
