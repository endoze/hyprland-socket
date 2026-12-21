//! Readers for the ways Hyprland writes values that JSON has no form for.
//! Each is used as a field's `deserialize_with`.

use super::Edges;
use serde::de::Error;
use serde::{Deserialize, Deserializer};

/// Reads a number that is -1 when there is nothing to refer to.
pub(super) fn index<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<i64>, D::Error> {
  let index = Option::<i64>::deserialize(deserializer)?;

  Ok(index.filter(|&index| index >= 0))
}

/// Reads a window address, which is zero for no window. Adds the `0x` prefix
/// that some fields lack.
pub(super) fn window<'de, D: Deserializer<'de>>(
  deserializer: D,
) -> Result<Option<String>, D::Error> {
  let address = String::deserialize(deserializer)?;
  let digits = address.strip_prefix("0x").unwrap_or(&address);

  Ok((!matches!(digits, "" | "0")).then(|| format!("0x{digits}")))
}

/// Reads a value whose `null` means the same as leaving it out.
pub(super) fn or_default<'de, D: Deserializer<'de>, T: Deserialize<'de> + Default>(
  deserializer: D,
) -> Result<T, D::Error> {
  Ok(Option::deserialize(deserializer)?.unwrap_or_default())
}

/// Reads edges sent as `[top, right, bottom, left]`.
pub(super) fn gaps<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Edges>, D::Error> {
  let gaps = Option::<[i64; 4]>::deserialize(deserializer)?;

  Ok(gaps.map(|[top, right, bottom, left]| Edges::new(top, right, bottom, left)))
}

/// Reads edges sent as `[left, top, right, bottom]`.
pub(super) fn reserved<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Edges, D::Error> {
  let [left, top, right, bottom] = Deserialize::deserialize(deserializer)?;

  Ok(Edges::new(top, right, bottom, left))
}

/// Reads the ID of a mirrored monitor, sent as text, or `none`.
pub(super) fn mirrored_monitor<'de, D: Deserializer<'de>>(
  deserializer: D,
) -> Result<Option<i64>, D::Error> {
  match String::deserialize(deserializer)?.as_str() {
    "none" => Ok(None),
    id => id.parse().map(Some).map_err(D::Error::custom),
  }
}

/// Reads a scroll factor, which is negative when none is set.
pub(super) fn scroll_factor<'de, D: Deserializer<'de>>(
  deserializer: D,
) -> Result<Option<f64>, D::Error> {
  let factor = Option::<f64>::deserialize(deserializer)?;

  Ok(factor.filter(|&factor| factor >= 0.0))
}

/// Reads a string that is empty when there is no value.
pub(super) fn non_empty<'de, D: Deserializer<'de>>(
  deserializer: D,
) -> Result<Option<String>, D::Error> {
  let text = Option::<String>::deserialize(deserializer)?;

  Ok(text.filter(|text| !text.is_empty()))
}

/// Reads a bool sent as the text `true` or `false`.
pub(super) fn quoted_bool<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
  let text = String::deserialize(deserializer)?;

  text.parse().map_err(D::Error::custom)
}
