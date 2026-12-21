//! Colour gradients.

use super::lua::ToLua;
use crate::Color;

/// One or more colours blended along a line, as used for window borders.
///
/// ```
/// use hyprland_socket::Color;
/// use hyprland_socket::dispatch::Gradient;
///
/// let border = Gradient::new(Color::rgb(0x33, 0xcc, 0xff))
///   .color(Color::rgb(0x00, 0xff, 0x99))
///   .angle(45);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Gradient {
  first: Color,
  rest: Vec<Color>,
  angle: Option<i32>,
}

impl Gradient {
  /// A single colour, until more are added.
  pub fn new(color: Color) -> Self {
    Self {
      first: color,
      rest: Vec::new(),
      angle: None,
    }
  }

  /// Adds a colour after the ones already there.
  #[must_use]
  pub fn color(mut self, color: Color) -> Self {
    self.rest.push(color);

    self
  }

  /// Sets the line's angle in degrees.
  #[must_use]
  pub fn angle(mut self, degrees: i32) -> Self {
    self.angle = Some(degrees);

    self
  }

  /// The colour in config syntax, if there is only one and no angle.
  pub(super) fn as_single(&self) -> Option<String> {
    (self.rest.is_empty() && self.angle.is_none()).then(|| self.first.to_string())
  }

  /// The colours and the angle in config syntax, separated by spaces.
  pub(super) fn words(&self) -> String {
    let angle = self.angle.map(|angle| format!("{angle}deg"));

    self.colors().chain(angle).collect::<Vec<_>>().join(" ")
  }

  /// Every colour, in config syntax.
  fn colors(&self) -> impl Iterator<Item = String> {
    std::iter::once(self.first)
      .chain(self.rest.iter().copied())
      .map(|color| color.to_string())
  }
}

impl From<Color> for Gradient {
  fn from(color: Color) -> Self {
    Self::new(color)
  }
}

impl ToLua for Gradient {
  fn to_lua(&self) -> String {
    let colors: Vec<_> = self.colors().map(|color| color.to_lua()).collect();
    let angle = self
      .angle
      .map(|angle| format!(", angle = {angle}"))
      .unwrap_or_default();

    format!("{{ colors = {{ {} }}{angle} }}", colors.join(", "))
  }
}
