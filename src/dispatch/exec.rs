//! Running a command with window rules.

use super::Dispatch;
use super::gradient::Gradient;
use super::lua::{Call, ToLua};

/// Runs a shell command, optionally with rules for the window it opens. `Ok`
/// means the shell started, not that the command worked.
///
/// A command starting with `[` is read as holding old-style rules. Use
/// [`ExecRaw`](super::ExecRaw) for one that really starts that way.
///
/// ```
/// use hyprland_socket::dispatch::ExecCmd;
///
/// let terminal = ExecCmd::new("example-terminal")
///   .rule("float", true)
///   .rule("size", (800, 600));
/// ```
///
/// Renders `hl.dsp.exec_cmd`.
#[derive(Debug, Clone, PartialEq)]
pub struct ExecCmd {
  command: String,
  rules: Vec<(String, RuleValue)>,
}

impl ExecCmd {
  /// Runs `command` with `/bin/sh -c`.
  pub fn new(command: impl Into<String>) -> Self {
    Self {
      command: command.into(),
      rules: Vec::new(),
    }
  }

  /// Applies a window rule, given by its name in Hyprland's config or one a
  /// plugin registered. Hyprland refuses to run the command if it does not
  /// know the rule or the value has the wrong type.
  #[must_use]
  pub fn rule(mut self, name: impl Into<String>, value: impl Into<RuleValue>) -> Self {
    self.rules.push((name.into(), value.into()));

    self
  }
}

impl From<ExecCmd> for Dispatch {
  fn from(dispatcher: ExecCmd) -> Self {
    let call = Call::new("hl.dsp.exec_cmd").arg(&dispatcher.command);

    Self::call(
      dispatcher
        .rules
        .iter()
        .fold(call, |call, (name, value)| call.any_field(name, value)),
    )
  }
}

/// The value of a window rule given to [`ExecCmd::rule`].
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum RuleValue {
  /// For rules that are on or off, such as `float`.
  Bool(bool),
  /// For whole numbers, such as `rounding`.
  Int(i64),
  /// For fractions, such as `rounding_power`.
  Float(f64),
  /// For everything else, in Hyprland's window rule syntax.
  Text(String),
  /// For `move`, `size`, `max_size` and `min_size`: two expressions, which may
  /// use variables such as `monitor_w` and `window_h`.
  Pair(String, String),
  /// For `border_color`.
  Gradient(Gradient),
}

impl ToLua for RuleValue {
  fn to_lua(&self) -> String {
    match self {
      Self::Bool(value) => value.to_lua(),
      Self::Int(value) => value.to_lua(),
      Self::Float(value) => value.to_lua(),
      Self::Text(value) => value.to_lua(),
      Self::Pair(x, y) => format!("{{ {}, {} }}", x.to_lua(), y.to_lua()),
      Self::Gradient(value) => value.to_lua(),
    }
  }
}

impl From<bool> for RuleValue {
  fn from(value: bool) -> Self {
    Self::Bool(value)
  }
}

impl From<i32> for RuleValue {
  fn from(value: i32) -> Self {
    Self::Int(value.into())
  }
}

impl From<f64> for RuleValue {
  fn from(value: f64) -> Self {
    Self::Float(value)
  }
}

impl From<&str> for RuleValue {
  fn from(value: &str) -> Self {
    Self::Text(value.to_owned())
  }
}

impl From<String> for RuleValue {
  fn from(value: String) -> Self {
    Self::Text(value)
  }
}

impl From<(i32, i32)> for RuleValue {
  fn from((x, y): (i32, i32)) -> Self {
    Self::Pair(x.to_string(), y.to_string())
  }
}

impl From<(&str, &str)> for RuleValue {
  fn from((x, y): (&str, &str)) -> Self {
    Self::Pair(x.to_owned(), y.to_owned())
  }
}

impl From<Gradient> for RuleValue {
  fn from(value: Gradient) -> Self {
    Self::Gradient(value)
  }
}
