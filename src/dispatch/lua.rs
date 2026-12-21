//! Rendering Lua values and calls.

use std::time::Duration;

/// A value with a Lua literal.
pub(super) trait ToLua {
  /// The literal, safe to place anywhere an expression may stand.
  fn to_lua(&self) -> String;
}

impl ToLua for str {
  /// Quotes and escapes the text so that it cannot end its own literal.
  fn to_lua(&self) -> String {
    let mut literal = String::with_capacity(self.len() + 2);

    literal.push('"');

    for c in self.chars() {
      match c {
        '"' => literal.push_str("\\\""),
        '\\' => literal.push_str("\\\\"),
        '\n' => literal.push_str("\\n"),
        '\r' => literal.push_str("\\r"),
        c if c.is_ascii_control() => literal.push_str(&format!("\\{:03}", u32::from(c))),
        c => literal.push(c),
      }
    }

    literal.push('"');

    literal
  }
}

impl ToLua for &str {
  fn to_lua(&self) -> String {
    str::to_lua(self)
  }
}

impl ToLua for String {
  fn to_lua(&self) -> String {
    self.as_str().to_lua()
  }
}

/// Implements [`ToLua`] for types whose `Display` form is a Lua literal.
macro_rules! display_is_lua {
  ($($type:ty),*) => {
    $(impl ToLua for $type {
      fn to_lua(&self) -> String {
        self.to_string()
      }
    })*
  };
}

display_is_lua!(bool, u8, u32, i32, i64);

impl ToLua for f64 {
  /// Infinities and NaN have no literal, so they become the division that
  /// yields them.
  fn to_lua(&self) -> String {
    if self.is_nan() {
      "0/0".to_owned()
    } else if self.is_infinite() {
      if *self > 0.0 { "1/0" } else { "-1/0" }.to_owned()
    } else {
      format!("{self:?}")
    }
  }
}

impl ToLua for Duration {
  /// The duration in seconds.
  fn to_lua(&self) -> String {
    self.as_secs_f64().to_lua()
  }
}

/// A call being built: positional arguments, then at most one table.
#[derive(Debug)]
pub(super) struct Call {
  function: &'static str,
  args: Vec<String>,
  fields: Vec<String>,
}

impl Call {
  /// Starts a call to `function`, given by its full path.
  pub(super) fn new(function: &'static str) -> Self {
    Self {
      function,
      args: Vec::new(),
      fields: Vec::new(),
    }
  }

  /// Adds a positional argument.
  pub(super) fn arg(mut self, value: &(impl ToLua + ?Sized)) -> Self {
    self.args.push(value.to_lua());

    self
  }

  /// Adds a table field. `key` must be a valid Lua name.
  pub(super) fn field(mut self, key: &'static str, value: &(impl ToLua + ?Sized)) -> Self {
    self.fields.push(format!("{key} = {}", value.to_lua()));

    self
  }

  /// Adds a table field if `value` is set. `key` must be a valid Lua name.
  pub(super) fn optional(self, key: &'static str, value: Option<&impl ToLua>) -> Self {
    match value {
      Some(value) => self.field(key, value),
      None => self,
    }
  }

  /// Adds a table field whose key may be any text.
  pub(super) fn any_field(mut self, key: &str, value: &impl ToLua) -> Self {
    self
      .fields
      .push(format!("[{}] = {}", key.to_lua(), value.to_lua()));

    self
  }

  /// The finished call. A table without fields is left out.
  pub(super) fn render(mut self) -> String {
    if !self.fields.is_empty() {
      self.args.push(format!("{{ {} }}", self.fields.join(", ")));
    }

    format!("{}({})", self.function, self.args.join(", "))
  }
}
