//! Config options and their values.

use super::Edges;
use serde::de::Error;
use serde::{Deserialize, Deserializer};
use std::collections::BTreeMap;

/// What Hyprland sends for a string option that has no value.
const NO_STRING: &str = "[[EMPTY]]";

/// A config option's value from
/// [`query::ConfigOption`](crate::query::ConfigOption).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ConfigOption {
  /// The option's name as asked for.
  pub option: String,
  /// Its current value.
  #[serde(flatten)]
  pub value: OptionValue,
  /// Whether the config sets it, rather than leaving the default.
  #[serde(default)]
  pub set: bool,
}

impl ConfigOption {
  /// Reads the reply for a string option, whose value Hyprland does not
  /// escape. `None` if `reply` has another shape, such as that of another type.
  pub(crate) fn from_unescaped(reply: &str) -> Option<Self> {
    let (option, rest) = reply.strip_prefix(r#"{"option": ""#)?.split_once('"')?;
    let (value, set) = rest
      .strip_prefix(r#", "str": ""#)?
      .rsplit_once(r#"", "set": "#)?;

    Some(Self {
      option: option.to_owned(),
      value: OptionValue::Str(unset_as_empty(value.to_owned())),
      set: set.trim_end().strip_suffix('}')?.trim_end().parse().ok()?,
    })
  }
}

/// The value of a config option.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum OptionValue {
  /// A whole number. A single colour is one too, as `0xAARRGGBB`.
  Int(i64),
  /// A switch.
  Bool(bool),
  /// A decimal number.
  Float(f64),
  /// Two numbers, such as an offset.
  Vec2([f64; 2]),
  /// Text, empty if unset. From an older Hyprland that escapes `"` and `\`,
  /// it keeps the escapes, because replies do not show which kind they are.
  #[serde(deserialize_with = "string")]
  Str(String),
  /// A size per side, such as gaps.
  #[serde(deserialize_with = "css")]
  Css(Edges),
  /// One or more `AARRGGBB` colours and an angle, such as `ffffffff 0deg`.
  Gradient(String),
  /// A value of a type only Hyprland or a plugin knows, in its text form.
  /// Before 0.57 this includes gaps and gradients.
  Custom(String),
  /// A font weight.
  FontWeight(String),
}

/// A config option described by [`Descriptions`](crate::query::Descriptions).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(from = "RawDescription")]
#[non_exhaustive]
pub struct OptionDescription {
  /// Name, such as `general:border_size`.
  pub name: String,
  /// What it does.
  pub description: String,
  /// Its default. Hyprland does not say what kind of text it sends here, so
  /// gradients, colours (as hex, or `-1` for unset) and font weights are all
  /// [`OptionValue::Str`].
  pub default: OptionValue,
  /// Its current value, in the same form as [`Self::default`].
  pub current: OptionValue,
  /// Smallest value allowed.
  pub min: Option<f64>,
  /// Largest value allowed.
  pub max: Option<f64>,
  /// Names for a number's values. Empty if they have none.
  pub choices: Vec<OptionChoice>,
}

/// A named value of a numeric config option.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OptionChoice {
  /// Name.
  pub name: String,
  /// The number it stands for.
  pub value: i64,
}

/// Wire shape of [`OptionDescription`]. An outer `None` is a field that was
/// not sent and an inner one is `null`. Only whole numbers have a `map`, and
/// only numbers and gaps have limits.
#[derive(Deserialize)]
struct RawDescription {
  name: String,
  description: String,
  default: RawValue,
  current: RawValue,
  #[serde(default, deserialize_with = "sent")]
  min: Option<Option<f64>>,
  max: Option<f64>,
  #[serde(default, deserialize_with = "sent")]
  map: Option<Option<Vec<BTreeMap<String, i64>>>>,
}

/// Wire shape of a value in [`RawDescription`].
#[derive(Deserialize)]
#[serde(untagged)]
enum RawValue {
  Bool(bool),
  Int(i64),
  Float(f64),
  Vec2([f64; 2]),
  Text(String),
}

impl RawValue {
  /// Settles the type. A float without a fraction looks like a whole number,
  /// and gaps look like any other text.
  fn typed(self, whole: bool, limited: bool) -> OptionValue {
    match self {
      Self::Bool(value) => OptionValue::Bool(value),
      Self::Int(value) if whole => OptionValue::Int(value),
      Self::Int(value) => OptionValue::Float(value as f64),
      Self::Float(value) => OptionValue::Float(value),
      Self::Vec2(value) => OptionValue::Vec2(value),
      Self::Text(value) => match parse_css(&value) {
        Some(edges) if limited => OptionValue::Css(edges),
        _ => OptionValue::Str(unset_as_empty(value)),
      },
    }
  }
}

impl From<RawDescription> for OptionDescription {
  fn from(raw: RawDescription) -> Self {
    let whole = raw.map.is_some();
    let limited = raw.min.is_some();

    Self {
      name: raw.name,
      description: raw.description,
      default: raw.default.typed(whole, limited),
      current: raw.current.typed(whole, limited),
      min: raw.min.flatten(),
      max: raw.max,
      choices: raw
        .map
        .flatten()
        .unwrap_or_default()
        .into_iter()
        .flatten()
        .map(|(name, value)| OptionChoice { name, value })
        .collect(),
    }
  }
}

/// Reads a field into `Some` even when it is `null`.
fn sent<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
  deserializer: D,
) -> Result<Option<T>, D::Error> {
  T::deserialize(deserializer).map(Some)
}

/// Reads a string option.
fn string<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
  String::deserialize(deserializer).map(unset_as_empty)
}

/// Reads gaps sent as text.
fn css<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Edges, D::Error> {
  let text = String::deserialize(deserializer)?;

  parse_css(&text).ok_or_else(|| D::Error::custom(format!("`{text}` is not four numbers")))
}

/// Reads four numbers, clockwise from the top.
fn parse_css(text: &str) -> Option<Edges> {
  let sides: Result<Vec<i64>, _> = text.split_whitespace().map(str::parse).collect();

  match sides.ok()?.as_slice() {
    &[top, right, bottom, left] => Some(Edges::new(top, right, bottom, left)),
    _ => None,
  }
}

/// Replaces Hyprland's marker for no string.
fn unset_as_empty(text: String) -> String {
  if text == NO_STRING {
    String::new()
  } else {
    text
  }
}
