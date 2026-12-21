//! Hyprland's version and build.

use serde::Deserialize;

/// Version and build details from [`query::Version`](crate::query::Version).
///
/// The `build_*` fields are the library versions Hyprland was built with and
/// the `system_*` ones those installed, or `unknown`. An older Hyprland leaves
/// out some fields, which are then empty.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
#[non_exhaustive]
pub struct Version {
  /// Version number, such as `0.57.0`.
  pub version: String,
  /// Git tag, such as `v0.57.0`.
  pub tag: String,
  /// Git branch.
  pub branch: String,
  /// Git commit hash.
  pub commit: String,
  /// Subject of the commit.
  #[serde(rename = "commit_message")]
  pub commit_message: String,
  /// Date of the commit.
  #[serde(rename = "commit_date")]
  pub commit_date: String,
  /// Number of commits in the history, as text.
  pub commits: String,
  /// Whether the source had uncommitted changes.
  pub dirty: bool,
  /// Build flags: `debug`, `no xwayland` and `nix`.
  pub flags: Vec<String>,
  /// aquamarine version built with.
  pub build_aquamarine: String,
  /// hyprlang version built with.
  pub build_hyprlang: String,
  /// hyprutils version built with.
  pub build_hyprutils: String,
  /// hyprcursor version built with.
  pub build_hyprcursor: String,
  /// hyprgraphics version built with.
  pub build_hyprgraphics: String,
  /// aquamarine version installed.
  pub system_aquamarine: String,
  /// hyprlang version installed.
  pub system_hyprlang: String,
  /// hyprutils version installed.
  pub system_hyprutils: String,
  /// hyprcursor version installed.
  pub system_hyprcursor: String,
  /// hyprgraphics version installed.
  pub system_hyprgraphics: String,
  /// Identifies the plugin ABI. A plugin must be built for the same one.
  pub abi_hash: String,
}
