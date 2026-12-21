//! Setting window properties.

use super::Dispatch;
use super::gradient::Gradient;
use super::lua::Call;
use crate::WindowSelector;

/// Overrides one of a window's properties.
///
/// Properties are typed because Hyprland 0.57 may crash on a size limit it
/// cannot read. Take the same care when writing this call by hand for
/// [`Dispatch::raw`].
///
/// ```
/// use hyprland_socket::dispatch::window::{FlagChange, Prop, PropFlag, SetProp};
///
/// let sharp = SetProp::new(Prop::Flag(PropFlag::NoBlur, FlagChange::Set(true)));
/// ```
///
/// Renders `hl.dsp.window.set_prop`.
#[derive(Debug, Clone, PartialEq)]
pub struct SetProp {
  prop: Prop,
  window: Option<WindowSelector>,
}

impl SetProp {
  /// Changes `prop` on the focused window.
  pub fn new(prop: Prop) -> Self {
    Self { prop, window: None }
  }

  /// The window to change, instead of the focused one.
  #[must_use]
  pub fn window(mut self, window: impl Into<WindowSelector>) -> Self {
    self.window = Some(window.into());

    self
  }
}

impl From<SetProp> for Dispatch {
  fn from(dispatcher: SetProp) -> Self {
    let (name, value) = dispatcher.prop.text();

    Self::call(
      Call::new("hl.dsp.window.set_prop")
        .field("prop", name)
        .field("value", &value)
        .optional("window", dispatcher.window.as_ref()),
    )
  }
}

/// A window property and its new value. Fractions must be finite.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Prop {
  /// The largest size the window may have (`max_size`).
  MaxSize {
    /// Width in pixels.
    width: u32,
    /// Height in pixels.
    height: u32,
  },
  /// The smallest size the window may have (`min_size`).
  MinSize {
    /// Width in pixels.
    width: u32,
    /// Height in pixels.
    height: u32,
  },
  /// The border while the window has focus, or `None` for no colour
  /// (`active_border_color`).
  ActiveBorderColor(Option<Gradient>),
  /// The border while the window lacks focus, or `None` for no colour
  /// (`inactive_border_color`).
  InactiveBorderColor(Option<Gradient>),
  /// Opacity while the window has focus, from 0 to 1 (`opacity`).
  Opacity(f32),
  /// Opacity while the window lacks focus, from 0 to 1 (`opacity_inactive`).
  OpacityInactive(f32),
  /// Opacity while the window is fullscreen, from 0 to 1
  /// (`opacity_fullscreen`).
  OpacityFullscreen(f32),
  /// Whether [`Prop::Opacity`] replaces the configured opacity instead of
  /// multiplying it (`opacity_override`).
  OpacityOverride(bool),
  /// The same for [`Prop::OpacityInactive`] (`opacity_inactive_override`).
  OpacityInactiveOverride(bool),
  /// The same for [`Prop::OpacityFullscreen`] (`opacity_fullscreen_override`).
  OpacityFullscreenOverride(bool),
  /// Border width in pixels (`border_size`).
  BorderSize(IntChange),
  /// Corner radius in pixels (`rounding`).
  Rounding(IntChange),
  /// Shape of the corners, where 2 is a circle (`rounding_power`).
  RoundingPower(FloatChange),
  /// Scroll speed factor for mice (`scroll_mouse`).
  ScrollMouse(FloatChange),
  /// Scroll speed factor for touchpads (`scroll_touchpad`).
  ScrollTouchpad(FloatChange),
  /// When the window keeps the session from going idle, or `None` to remove
  /// the override (`idle_inhibit`).
  IdleInhibit(Option<IdleInhibit>),
  /// Animation style, such as `slide`, or `None` to remove the override
  /// (`animation`).
  Animation(Option<String>),
  /// A property that is on or off.
  Flag(PropFlag, FlagChange),
}

impl Prop {
  /// Hyprland's name for the property, and the value as it reads it.
  fn text(&self) -> (&'static str, String) {
    match self {
      Self::MaxSize { width, height } => ("max_size", format!("{width} {height}")),
      Self::MinSize { width, height } => ("min_size", format!("{width} {height}")),
      Self::ActiveBorderColor(color) => ("active_border_color", border(color.as_ref())),
      Self::InactiveBorderColor(color) => ("inactive_border_color", border(color.as_ref())),
      Self::Opacity(value) => ("opacity", value.to_string()),
      Self::OpacityInactive(value) => ("opacity_inactive", value.to_string()),
      Self::OpacityFullscreen(value) => ("opacity_fullscreen", value.to_string()),
      Self::OpacityOverride(value) => ("opacity_override", value.to_string()),
      Self::OpacityInactiveOverride(value) => ("opacity_inactive_override", value.to_string()),
      Self::OpacityFullscreenOverride(value) => ("opacity_fullscreen_override", value.to_string()),
      Self::BorderSize(change) => ("border_size", change.text()),
      Self::Rounding(change) => ("rounding", change.text()),
      Self::RoundingPower(change) => ("rounding_power", change.text()),
      Self::ScrollMouse(change) => ("scroll_mouse", change.text()),
      Self::ScrollTouchpad(change) => ("scroll_touchpad", change.text()),
      Self::IdleInhibit(mode) => (
        "idle_inhibit",
        mode.map_or_else(unset, |mode| mode.number().to_string()),
      ),
      Self::Animation(style) => ("animation", style.clone().unwrap_or_else(unset)),
      Self::Flag(flag, change) => (flag.name(), change.text().to_owned()),
    }
  }
}

/// The value that removes an override.
fn unset() -> String {
  "unset".to_owned()
}

/// The value of a border colour property.
fn border(gradient: Option<&Gradient>) -> String {
  match gradient {
    None => "-1".to_owned(),
    Some(gradient) => match gradient.as_single() {
      Some(color) => color,
      // Hyprland 0.57 skips the first of several words, so put one there that
      // is not a colour.
      None => format!("gradient {}", gradient.words()),
    },
  }
}

/// A change to a whole-number property.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IntChange {
  /// Replaces the value.
  Set(u32),
  /// Adds to the value, or subtracts from it if negative.
  By(i32),
  /// Removes the override.
  Unset,
}

impl IntChange {
  /// The change as Hyprland reads it.
  fn text(self) -> String {
    match self {
      Self::Set(value) => value.to_string(),
      Self::By(amount) => format!("relative {amount}"),
      Self::Unset => unset(),
    }
  }
}

/// A change to a property that may be a fraction.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum FloatChange {
  /// Replaces the value.
  Set(f32),
  /// Adds to the value, or subtracts from it if negative.
  By(f32),
  /// Removes the override.
  Unset,
}

impl FloatChange {
  /// The change as Hyprland reads it.
  fn text(self) -> String {
    match self {
      Self::Set(value) => value.to_string(),
      Self::By(amount) => format!("relative {amount}"),
      Self::Unset => unset(),
    }
  }
}

/// A change to a property that is on or off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum FlagChange {
  /// Turns it on or off.
  Set(bool),
  /// Switches it to the other state.
  Toggle,
  /// Removes the override.
  Unset,
}

impl FlagChange {
  /// The change as Hyprland reads it.
  fn text(self) -> &'static str {
    match self {
      Self::Set(true) => "true",
      Self::Set(false) => "false",
      Self::Toggle => "toggle",
      Self::Unset => "unset",
    }
  }
}

/// When a window keeps the session from going idle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IdleInhibit {
  /// Never.
  Never,
  /// As long as the window is open.
  Always,
  /// While the window is fullscreen.
  Fullscreen,
  /// While the window has focus.
  Focus,
}

impl IdleInhibit {
  /// Hyprland's number for the mode.
  fn number(self) -> u8 {
    match self {
      Self::Never => 0,
      Self::Always => 1,
      Self::Fullscreen => 2,
      Self::Focus => 3,
    }
  }
}

/// Defines [`PropFlag`] and the name each variant is sent as.
macro_rules! prop_flags {
  ($($(#[$meta:meta])* $variant:ident = $name:literal,)+) => {
    /// A window property that is on or off.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    #[non_exhaustive]
    pub enum PropFlag {
      $(
        $(#[$meta])*
        #[doc = concat!("(`", $name, "`).")]
        $variant,
      )+
    }

    impl PropFlag {
      /// Hyprland's name for the property.
      fn name(self) -> &'static str {
        match self {
          $(Self::$variant => $name,)+
        }
      }
    }
  };
}

prop_flags! {
  /// Takes input even if the application says it does not
  AllowsInput = "allows_input",
  /// Has borders and other decorations
  Decorate = "decorate",
  /// Gets focus when the application asks for it
  FocusOnActivate = "focus_on_activate",
  /// Keeps its aspect ratio when resized with the mouse
  KeepAspectRatio = "keep_aspect_ratio",
  /// Is scaled without smoothing
  NearestNeighbor = "nearest_neighbor",
  /// Is not animated
  NoAnim = "no_anim",
  /// Has no blur behind it
  NoBlur = "no_blur",
  /// Is not dimmed when it lacks focus
  NoDim = "no_dim",
  /// Cannot get focus
  NoFocus = "no_focus",
  /// Ignores the application's maximum size
  NoMaxSize = "no_max_size",
  /// Has no shadow
  NoShadow = "no_shadow",
  /// Has no glow
  NoGlow = "no_glow",
  /// Does not wobble
  NoWobble = "no_wobble",
  /// Cannot turn off key bindings
  NoShortcutsInhibit = "no_shortcuts_inhibit",
  /// Is drawn as if it had no transparency
  Opaque = "opaque",
  /// Has everything around it dimmed
  DimAround = "dim_around",
  /// Has its alpha channel ignored
  ForceRgbx = "force_rgbx",
  /// Tells the application about every fullscreen change
  SyncFullscreen = "sync_fullscreen",
  /// May tear
  Immediate = "immediate",
  /// Blurs the wallpaper instead of the windows below
  Xray = "xray",
  /// Is drawn at full rate while hidden
  RenderUnfocused = "render_unfocused",
  /// Does not get focus from the mouse moving over it
  NoFollowMouse = "no_follow_mouse",
  /// Is left out of screen sharing
  NoScreenShare = "no_screen_share",
  /// Does not use adaptive sync
  NoVrr = "no_vrr",
  /// Does not switch the monitor to HDR
  NoAutoHdr = "no_auto_hdr",
  /// Keeps its floating size after being closed and opened again
  PersistentSize = "persistent_size",
  /// Keeps focus for as long as it is open
  StayFocused = "stay_focused",
}
