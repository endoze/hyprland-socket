//! Compositor status.

use serde::Deserialize;

/// Compositor status from [`query::Status`](crate::query::Status).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
#[non_exhaustive]
pub struct Status {
  /// Config provider in use: `lua`, or `hyprlang` for the legacy format.
  pub config_provider: String,
}
