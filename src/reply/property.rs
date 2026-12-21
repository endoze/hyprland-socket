//! Window properties.

use serde::Deserialize;

/// The value of a window property from
/// [`WindowProperty`](crate::query::WindowProperty).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum PropertyValue {
  /// A switch, such as `no_blur`.
  Bool(bool),
  /// A number, such as `opacity` or `border_size`. For `idle_inhibit` it is 0
  /// for none, 1 for always, 2 for fullscreen and 3 for focus.
  Number(f64),
  /// Width and height, for `min_size` and `max_size`. `None` is no limit.
  Size([Option<f64>; 2]),
  /// Text, such as `animation`, or a border colour like `ffffffff 0deg`.
  Text(String),
}
