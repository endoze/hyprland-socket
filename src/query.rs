//! Queries: requests whose reply is data about the instance.
//!
//! Some share a name with the reply they decode to: [`query::Devices`](Devices)
//! is the question and [`crate::Devices`] the answer.
//!
//! A field that an older Hyprland does not send reads as empty, zero, `false`
//! or `None`, unless its documentation says otherwise.
//!
//! Hyprland ends the arguments of a query at a space. Constructors that take
//! arguments return [`Error::InvalidRequest`](crate::Error::InvalidRequest) if
//! one is empty or holds whitespace.

use crate::request::{Request, check_argument, decode_json};
use crate::{Result, WindowSelector, reply};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Defines queries that take no arguments and whose JSON reply has the shape
/// of the typed one.
macro_rules! json_queries {
  ($($(#[$doc:meta])* $name:ident = $text:literal => $reply:ty;)*) => {$(
    $(#[$doc])*
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct $name;

    impl Request for $name {
      type Reply = $reply;

      fn encode(&self) -> String {
        $text.to_owned()
      }

      fn decode(&self, reply: &str) -> Result<Self::Reply> {
        decode_json(self, reply)
      }
    }
  )*};
}

json_queries! {
  /// Every workspace (`j/workspaces`).
  Workspaces = "j/workspaces" => Vec<reply::Workspace>;

  /// The focused workspace (`j/activeworkspace`). While a special workspace
  /// is open, this is the one underneath.
  ActiveWorkspace = "j/activeworkspace" => reply::Workspace;

  /// The rules for workspaces (`j/workspacerules`).
  WorkspaceRules = "j/workspacerules" => Vec<reply::WorkspaceRule>;

  /// The enabled monitors (`j/monitors`), without those that mirror another.
  Monitors = "j/monitors" => Vec<reply::Monitor>;

  /// Every monitor, including disabled and mirroring ones (`j/monitors all`).
  AllMonitors = "j/monitors all" => Vec<reply::Monitor>;

  /// Every mapped window (`j/clients`).
  Clients = "j/clients" => Vec<reply::Client>;

  /// The layer surfaces of each enabled monitor, by monitor name
  /// (`j/layers`).
  Layers = "j/layers" => BTreeMap<String, reply::MonitorLayers>;

  /// The input devices (`j/devices`). Fails to decode while a keyboard has no
  /// active layout, because Hyprland's reply is not valid JSON then.
  Devices = "j/devices" => reply::Devices;

  /// The loaded plugins (`j/plugin list`).
  Plugins = "j/plugin list" => Vec<reply::Plugin>;

  /// The key bindings (`j/binds`).
  Binds = "j/binds" => Vec<reply::Bind>;

  /// The shortcuts applications have registered (`j/globalshortcuts`).
  GlobalShortcuts = "j/globalshortcuts" => Vec<reply::GlobalShortcut>;

  /// The cursor's position (`j/cursorpos`).
  CursorPosition = "j/cursorpos" => reply::CursorPosition;

  /// The animations and their curves (`j/animations`).
  Animations = "j/animations" => reply::Animations;

  /// What the config uses that will go away, each as `<option>: <reason>`
  /// (`j/deprecated-config`).
  DeprecatedConfig = "j/deprecated-config" => Vec<String>;

  /// Hyprland's version and build details (`j/version`).
  Version = "j/version" => reply::Version;

  /// The compositor's status (`j/status`). Hyprland before 0.57 does not know
  /// this request, so its reply fails to decode.
  Status = "j/status" => reply::Status;
}

/// The focused window, or `None` when no window has focus
/// (`j/activewindow`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveWindow;

impl Request for ActiveWindow {
  type Reply = Option<reply::Client>;

  fn encode(&self) -> String {
    "j/activewindow".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    if reply.trim() == "{}" {
      return Ok(None);
    }

    decode_json(self, reply).map(Some)
  }
}

/// What is drawn around a window, or `None` when no window matches
/// (`j/decorations`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decorations {
  window: WindowSelector,
}

impl Decorations {
  /// Asks about the first window matching `window`. Fails if its selector text
  /// holds whitespace.
  pub fn new(window: impl Into<WindowSelector>) -> Result<Self> {
    let window = window.into();
    let query = Self {
      window: window.clone(),
    };

    check_argument(query, &window.to_string())
  }
}

impl Request for Decorations {
  type Reply = Option<Vec<reply::Decoration>>;

  fn encode(&self) -> String {
    format!("j/decorations {}", self.window)
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    if reply.trim() == "none" {
      return Ok(None);
    }

    decode_json(self, reply).map(Some)
  }
}

/// The active submap, or `None` in the default one (`j/submap`). A submap
/// that is itself called `default` reads as `None` too.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Submap;

impl Request for Submap {
  type Reply = Option<String>;

  fn encode(&self) -> String {
    "j/submap".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    let submap: String = decode_json(self, reply)?;

    Ok((submap != "default").then_some(submap))
  }
}

/// The errors in the config, one per line of Hyprland's message
/// (`j/configerrors`). A dispatcher or Lua evaluation replaces them with its
/// own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfigErrors;

impl Request for ConfigErrors {
  type Reply = Vec<String>;

  fn encode(&self) -> String {
    "j/configerrors".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    let mut errors: Vec<String> = decode_json(self, reply)?;

    errors.retain(|error| !error.is_empty());

    Ok(errors)
  }
}

/// Whether the session is locked (`j/locked`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Locked;

impl Request for Locked {
  type Reply = bool;

  fn encode(&self) -> String {
    "j/locked".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    /// Wire shape of the reply.
    #[derive(Deserialize)]
    struct Wire {
      locked: bool,
    }

    decode_json(self, reply).map(|wire: Wire| wire.locked)
  }
}

/// The splash text (`splash`), which Hyprland sends only as plain text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Splash;

impl Request for Splash {
  type Reply = String;

  fn encode(&self) -> String {
    "splash".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    Ok(reply.trim_end().to_owned())
  }
}

/// A report about the instance and its host for people to read
/// (`systeminfo`). It is plain text without a stable format, and includes
/// the host name and monitor serial numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemInfo;

impl Request for SystemInfo {
  type Reply = String;

  fn encode(&self) -> String {
    "systeminfo".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    Ok(reply.to_owned())
  }
}

/// Every built-in config option with its description, default and current
/// value (`j/descriptions`). Options added by plugins are not included.
///
/// Hyprland does not escape the text. One config value containing `"` or `\`
/// can make the whole reply fail to decode. It can also change a value without
/// an error, because `\b` in a regex then reads as the JSON escape for a
/// backspace. [`ConfigOption`] reads such a value as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Descriptions;

impl Request for Descriptions {
  type Reply = Vec<reply::OptionDescription>;

  fn encode(&self) -> String {
    "j/descriptions".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    /// Wire shape of an entry, which is `{}` for a type Hyprland itself
    /// cannot describe.
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Entry {
      Option(Box<reply::OptionDescription>),
      Undescribed(Empty),
    }

    /// Accepts `{}` only.
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Empty {}

    let entries: Vec<Entry> = decode_json(self, reply)?;

    Ok(
      entries
        .into_iter()
        .filter_map(|entry| match entry {
          Entry::Option(option) => Some(*option),
          Entry::Undescribed(Empty {}) => None,
        })
        .collect(),
    )
  }
}

/// The value of a config option (`j/getoption`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigOption {
  option: String,
}

impl ConfigOption {
  /// Asks for `option`, such as `general:border_size`. Fails if `option` is
  /// empty or holds whitespace. An option that does not exist fails to decode,
  /// and so does one whose type Hyprland cannot send, such as a font weight on
  /// 0.57.
  pub fn new(option: impl Into<String>) -> Result<Self> {
    let option = option.into();
    let query = Self {
      option: option.clone(),
    };

    check_argument(query, &option)
  }
}

impl Request for ConfigOption {
  type Reply = reply::ConfigOption;

  fn encode(&self) -> String {
    format!("j/getoption {}", self.option)
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    match reply::ConfigOption::from_unescaped(reply) {
      Some(option) => Ok(option),
      None => decode_json(self, reply),
    }
  }
}

/// A property of a window, such as its opacity or border size
/// (`j/getprop`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowProperty {
  window: WindowSelector,
  property: String,
}

impl WindowProperty {
  /// Asks for `property`, named as in window rules with underscores, such as
  /// `no_blur`. Fails if `property` is empty, or if it or the selector text of
  /// `window` holds whitespace. An unknown window or property fails to decode.
  pub fn new(window: impl Into<WindowSelector>, property: impl Into<String>) -> Result<Self> {
    let window = window.into();
    let property = property.into();
    let query = Self {
      window: window.clone(),
      property: property.clone(),
    };

    check_argument(query, &window.to_string()).and_then(|query| check_argument(query, &property))
  }
}

impl Request for WindowProperty {
  type Reply = reply::PropertyValue;

  fn encode(&self) -> String {
    format!("j/getprop {} {}", self.window, self.property)
  }

  fn decode(&self, reply: &str) -> Result<Self::Reply> {
    /// Wire shape of the reply, an object with the property as its only key.
    #[derive(Deserialize)]
    #[serde(try_from = "BTreeMap<String, reply::PropertyValue>")]
    struct Wire(reply::PropertyValue);

    impl TryFrom<BTreeMap<String, reply::PropertyValue>> for Wire {
      type Error = &'static str;

      fn try_from(
        properties: BTreeMap<String, reply::PropertyValue>,
      ) -> std::result::Result<Self, Self::Error> {
        let value = properties.into_values().next();

        value.map(Self).ok_or("the reply holds no property")
      }
    }

    decode_json(self, reply).map(|Wire(value)| value)
  }
}
