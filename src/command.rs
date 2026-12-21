//! Commands: requests that change the instance and answer only with success
//! or a reason for failure. The dispatch command is in [`crate::dispatch`].
//!
//! Hyprland replies `ok` to a command that succeeds, and any other reply is
//! returned as [`Error::Rejected`](crate::Error::Rejected) with its message.
//! [`Repl`] is the exception, because its reply is whatever the code prints.
//!
//! Hyprland ends some arguments at a space. Constructors for those return
//! [`Error::InvalidRequest`](crate::Error::InvalidRequest) if the argument is
//! empty or holds whitespace.

use crate::request::{Request, check_argument, decode_ok};
use crate::{Color, Result};
use std::time::Duration;

/// Reloads the config (`reload`). Succeeds even if the config has errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Reload {
  full_reset: bool,
}

impl Reload {
  /// Reloads the config files.
  pub fn new() -> Self {
    Self::default()
  }

  /// Rebuilds Hyprland's config state from nothing and drops its caches.
  pub fn full_reset() -> Self {
    Self { full_reset: true }
  }
}

impl Request for Reload {
  type Reply = ();

  fn encode(&self) -> String {
    if self.full_reset {
      "reload full-reset".to_owned()
    } else {
      "reload".to_owned()
    }
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// Reloads the shaders (`reloadshaders`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReloadShaders {
  dir: Option<String>,
}

impl ReloadShaders {
  /// Reloads the shaders from Hyprland's usual places.
  pub fn new() -> Self {
    Self::default()
  }

  /// Reloads the shaders, preferring the files in `dir`. Fails if `dir` is
  /// empty or holds whitespace.
  pub fn from_dir(dir: impl Into<String>) -> Result<Self> {
    let dir = dir.into();
    let command = Self {
      dir: Some(dir.clone()),
    };

    check_argument(command, &dir)
  }
}

impl Request for ReloadShaders {
  type Reply = ();

  fn encode(&self) -> String {
    match &self.dir {
      Some(dir) => format!("{NO_FLAGS}reloadshaders {dir}"),
      None => "reloadshaders".to_owned(),
    }
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// Shows a notification in Hyprland's overlay (`notify`).
///
/// ```
/// use hyprland_socket::command::{Notify, NotifyIcon};
/// use hyprland_socket::{Color, Request};
/// use std::time::Duration;
///
/// let notify = Notify::new(NotifyIcon::Info, Duration::from_secs(2), "Hello")
///   .color(Color::rgb(0, 128, 255))
///   .font_size(20);
/// assert_eq!(
///   notify.encode(),
///   "notify 1 2000 rgba(0080ffff) fontsize:20 Hello"
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notify {
  icon: NotifyIcon,
  duration: Duration,
  color: Option<Color>,
  font_size: u32,
  message: String,
}

impl Notify {
  /// Shows `message` for `duration`, in the icon's own colour and Hyprland's
  /// default font size. Hyprland counts whole milliseconds and refuses more
  /// than about 24 days.
  pub fn new(icon: NotifyIcon, duration: Duration, message: impl Into<String>) -> Self {
    Self {
      icon,
      duration,
      color: None,
      font_size: 13,
      message: message.into(),
    }
  }

  /// Uses `color` in place of the icon's own.
  #[must_use]
  pub fn color(self, color: Color) -> Self {
    Self {
      color: Some(color),
      ..self
    }
  }

  /// Sets the font size, which is 13 by default.
  #[must_use]
  pub fn font_size(self, font_size: u32) -> Self {
    Self { font_size, ..self }
  }
}

impl Request for Notify {
  type Reply = ();

  /// Always names a font size, because Hyprland would read one from a message
  /// that starts with `fontsize:`.
  fn encode(&self) -> String {
    let color = self
      .color
      .map_or_else(|| "0".to_owned(), |color| color.to_string());

    format!(
      "notify {} {} {color} fontsize:{} {}",
      self.icon.number(),
      self.duration.as_millis(),
      self.font_size,
      self.message
    )
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// The icon of a [`Notify`], which also sets its default colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NotifyIcon {
  /// A warning sign.
  Warning,
  /// An information sign.
  Info,
  /// A hint.
  Hint,
  /// An error sign.
  Error,
  /// A question.
  Confused,
  /// A check mark.
  Ok,
  /// No icon.
  None,
}

impl NotifyIcon {
  /// Hyprland's number for the icon.
  fn number(self) -> u8 {
    match self {
      Self::Warning => 0,
      Self::Info => 1,
      Self::Hint => 2,
      Self::Error => 3,
      Self::Confused => 4,
      Self::Ok => 5,
      Self::None => 6,
    }
  }
}

/// Dismisses notifications (`dismissnotify`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DismissNotify {
  count: Option<u32>,
}

impl DismissNotify {
  /// Dismisses every notification.
  pub fn all() -> Self {
    Self { count: None }
  }

  /// Dismisses the `count` oldest notifications.
  pub fn oldest(count: u32) -> Self {
    Self { count: Some(count) }
  }
}

impl Request for DismissNotify {
  type Reply = ();

  fn encode(&self) -> String {
    match self.count {
      Some(count) => format!("dismissnotify {count}"),
      None => "dismissnotify".to_owned(),
    }
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// Shows or clears the config error banner (`seterror`). A config reload also
/// replaces it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetError {
  banner: Option<(Color, String)>,
}

impl SetError {
  /// Shows `message` in the banner, with a border in `color`.
  pub fn new(color: Color, message: impl Into<String>) -> Self {
    Self {
      banner: Some((color, message.into())),
    }
  }

  /// Removes the banner.
  pub fn clear() -> Self {
    Self { banner: None }
  }
}

impl Request for SetError {
  type Reply = ();

  fn encode(&self) -> String {
    match &self.banner {
      Some((color, message)) => format!("{NO_FLAGS}seterror {color} {message}"),
      None => "seterror disable".to_owned(),
    }
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// Switches a keyboard's layout (`switchxkblayout`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchXkbLayout {
  device: String,
  layout: String,
}

impl SwitchXkbLayout {
  /// Switches `device` to `layout`.
  ///
  /// `device` is a [`Keyboard::name`](crate::Keyboard::name), `main` for the
  /// main keyboard, or `all`. `layout` is an [`XkbLayout`], or the same as
  /// text: `next`, `prev`, or an index. Fails if either is empty or holds
  /// whitespace.
  pub fn new(device: impl Into<String>, layout: impl Into<String>) -> Result<Self> {
    let device = device.into();
    let layout = layout.into();
    let command = Self {
      device: device.clone(),
      layout: layout.clone(),
    };

    check_argument(command, &device).and_then(|command| check_argument(command, &layout))
  }
}

impl Request for SwitchXkbLayout {
  type Reply = ();

  fn encode(&self) -> String {
    format!("switchxkblayout {} {}", self.device, self.layout)
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// Which of a keyboard's layouts [`SwitchXkbLayout`] picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum XkbLayout {
  /// The one after the active layout, wrapping around.
  Next,
  /// The one before the active layout, wrapping around.
  Previous,
  /// The one at this position in the keyboard's layouts, counted from 0.
  Index(u32),
}

impl From<XkbLayout> for String {
  /// The layout as Hyprland's text.
  fn from(layout: XkbLayout) -> Self {
    match layout {
      XkbLayout::Next => "next".to_owned(),
      XkbLayout::Previous => "prev".to_owned(),
      XkbLayout::Index(index) => index.to_string(),
    }
  }
}

/// Sets the cursor theme and size (`setcursor`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetCursor {
  theme: String,
  size: u32,
}

impl SetCursor {
  /// Uses `theme` at `size`, which must not be 0. An empty `theme` is the
  /// default one. Hyprland falls back without an error if it has no such
  /// theme.
  pub fn new(theme: impl Into<String>, size: u32) -> Self {
    Self {
      theme: theme.into(),
      size,
    }
  }
}

impl Request for SetCursor {
  type Reply = ();

  fn encode(&self) -> String {
    format!("{NO_FLAGS}setcursor {} {}", self.theme, self.size)
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// Creates a virtual output (`output create`).
///
/// The reply does not say what Hyprland called the output, so give it a name
/// to find it again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateOutput {
  backend: OutputBackend,
  name: Option<String>,
}

impl CreateOutput {
  /// Creates an output on `backend` and lets Hyprland name it.
  pub fn new(backend: OutputBackend) -> Self {
    Self {
      backend,
      name: None,
    }
  }

  /// Names the output. Fails if `name` is empty or holds whitespace.
  pub fn name(self, name: impl Into<String>) -> Result<Self> {
    let name = name.into();
    let command = Self {
      name: Some(name.clone()),
      ..self
    };

    check_argument(command, &name)
  }
}

impl Request for CreateOutput {
  type Reply = ();

  fn encode(&self) -> String {
    let backend = self.backend.name();

    match &self.name {
      Some(name) => format!("output create {backend} {name}"),
      None => format!("output create {backend}"),
    }
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// What a [`CreateOutput`] output is made with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OutputBackend {
  /// An output that is not shown anywhere.
  Headless,
  /// A window in the parent compositor. Works only when Hyprland itself runs
  /// inside another one.
  Wayland,
  /// Whichever Hyprland has.
  Auto,
}

impl OutputBackend {
  /// Hyprland's word for the backend.
  fn name(self) -> &'static str {
    match self {
      Self::Headless => "headless",
      Self::Wayland => "wayland",
      Self::Auto => "auto",
    }
  }
}

/// Removes an output made by [`CreateOutput`] (`output remove`). Hyprland
/// refuses to remove a real monitor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoveOutput {
  name: String,
}

impl RemoveOutput {
  /// Removes the output called `name`. Fails if `name` is empty or holds
  /// whitespace.
  pub fn new(name: impl Into<String>) -> Result<Self> {
    let name = name.into();

    check_argument(Self { name: name.clone() }, &name)
  }
}

impl Request for RemoveOutput {
  type Reply = ();

  fn encode(&self) -> String {
    format!("output remove {}", self.name)
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// Loads a plugin (`plugin load`).
///
/// Hyprland may ask the user for permission first, and replies only once they
/// have answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadPlugin {
  path: String,
}

impl LoadPlugin {
  /// Loads the plugin at `path`, which must be absolute. Fails if `path` is
  /// empty or holds whitespace.
  pub fn new(path: impl Into<String>) -> Result<Self> {
    let path = path.into();

    check_argument(Self { path: path.clone() }, &path)
  }
}

impl Request for LoadPlugin {
  type Reply = ();

  fn encode(&self) -> String {
    format!("plugin load {}", self.path)
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// Unloads a plugin (`plugin unload`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnloadPlugin {
  path: String,
}

impl UnloadPlugin {
  /// Unloads the plugin that was loaded from `path`. Fails if `path` is empty
  /// or holds whitespace.
  pub fn new(path: impl Into<String>) -> Result<Self> {
    let path = path.into();

    check_argument(Self { path: path.clone() }, &path)
  }
}

impl Request for UnloadPlugin {
  type Reply = ();

  fn encode(&self) -> String {
    format!("plugin unload {}", self.path)
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// Starts kill mode (`kill`), in which the next window the user clicks is
/// killed. Escape leaves it. Succeeds at once, without waiting for the click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kill;

impl Request for Kill {
  type Reply = ();

  fn encode(&self) -> String {
    "kill".to_owned()
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// Runs Lua code in the compositor to change something (`eval`). Use [`Repl`]
/// to read a value back.
///
/// What the code returns or prints is discarded. It is refused if it does not
/// compile, raises an error, runs for too long, or calls a Hyprland function
/// that reports a problem. In that last case the rest of the code still ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Eval {
  code: String,
}

impl Eval {
  /// Runs `code`, which may span several lines.
  pub fn new(code: impl Into<String>) -> Self {
    Self { code: code.into() }
  }
}

impl Request for Eval {
  type Reply = ();

  fn encode(&self) -> String {
    format!("eval {}", self.code)
  }

  fn decode(&self, reply: &str) -> Result<()> {
    decode_ok(self, reply)
  }
}

/// Runs Lua code in the compositor and returns its output as text (`repl`).
/// Use [`Eval`] when only success or failure matters.
///
/// The output has one line for each `print` call and then one for the values
/// the code returns, with tabs between the values on a line. Code with no
/// output returns `ok`.
///
/// # Errors
///
/// This never fails with [`Error::Rejected`](crate::Error::Rejected). Hyprland
/// sends a Lua error as text starting with `error: `, which is no different
/// from code that printed the same, so the text is returned as it came. If the
/// code has any output, Hyprland leaves out the problems its functions
/// reported.
///
/// ```
/// use hyprland_socket::Request;
/// use hyprland_socket::command::Repl;
///
/// let sum = Repl::new("1 + 1");
/// assert_eq!(sum.decode("2")?, "2");
/// # Ok::<(), hyprland_socket::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repl {
  code: String,
}

impl Repl {
  /// Runs `code`, an expression or any number of statements.
  pub fn new(code: impl Into<String>) -> Self {
    Self { code: code.into() }
  }
}

impl Request for Repl {
  type Reply = String;

  fn encode(&self) -> String {
    format!("{NO_FLAGS}repl {}", self.code)
  }

  fn decode(&self, reply: &str) -> Result<String> {
    Ok(reply.to_owned())
  }
}

/// An empty flag list. Hyprland reads letters before the first `/` as flags,
/// so an argument holding a `/` would make the `r` in a command's name ask
/// for a refresh of its state.
const NO_FLAGS: &str = "/";
