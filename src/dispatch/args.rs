//! Argument values shared by several dispatchers.

use super::lua::ToLua;
use super::macros::words;

words! {
  /// A direction on screen.
  Direction {
    /// To the left.
    Left = "left",
    /// To the right.
    Right = "right",
    /// Upwards.
    Up = "up",
    /// Downwards.
    Down = "down",
  }
}

words! {
  /// What to do to something that is on or off. Hyprland's default is
  /// [`ToggleAction::Toggle`].
  ToggleAction {
    /// Switch to the other state.
    Toggle = "toggle",
    /// Turn it on.
    Enable = "enable",
    /// Turn it off.
    Disable = "disable",
  }
}

words! {
  /// A key press sent by [`SendKeyState`](super::SendKeyState).
  KeyState {
    /// The key goes down.
    Down = "down",
    /// The key comes up.
    Up = "up",
    /// The key repeats while held.
    Repeat = "repeat",
  }
}

/// A modifier key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Modifier {
  /// Shift.
  Shift,
  /// Caps Lock.
  Caps,
  /// Control.
  Ctrl,
  /// Alt, also known as Mod1.
  Alt,
  /// Mod2, usually Num Lock.
  Mod2,
  /// Mod3.
  Mod3,
  /// Super, also known as Mod4, Win, Logo or Meta.
  Super,
  /// Mod5.
  Mod5,
}

impl Modifier {
  /// Hyprland's name for the modifier.
  fn name(self) -> &'static str {
    match self {
      Self::Shift => "SHIFT",
      Self::Caps => "CAPS",
      Self::Ctrl => "CTRL",
      Self::Alt => "ALT",
      Self::Mod2 => "MOD2",
      Self::Mod3 => "MOD3",
      Self::Super => "SUPER",
      Self::Mod5 => "MOD5",
    }
  }
}

/// The modifiers held during a key press. The default is none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Modifiers(Vec<Modifier>);

impl From<Modifier> for Modifiers {
  fn from(modifier: Modifier) -> Self {
    Self(vec![modifier])
  }
}

impl<const N: usize> From<[Modifier; N]> for Modifiers {
  fn from(modifiers: [Modifier; N]) -> Self {
    Self(modifiers.into())
  }
}

impl FromIterator<Modifier> for Modifiers {
  fn from_iter<I: IntoIterator<Item = Modifier>>(modifiers: I) -> Self {
    Self(modifiers.into_iter().collect())
  }
}

impl ToLua for Modifiers {
  fn to_lua(&self) -> String {
    let names: Vec<_> = self.0.iter().map(|modifier| modifier.name()).collect();

    names.join(" ").to_lua()
  }
}

/// A key or mouse button.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Key {
  /// An xkb keysym name in any case, such as `Return` or `f`. Hyprland does
  /// not refuse an unknown name, and may send some other key instead.
  Name(String),
  /// A keycode.
  Code(u32),
  /// A mouse button's event code. The left button is 272, the lowest allowed.
  Mouse(u32),
}

impl From<&str> for Key {
  /// Takes `name` as [`Key::Name`].
  fn from(name: &str) -> Self {
    Self::Name(name.to_owned())
  }
}

impl From<String> for Key {
  /// Takes `name` as [`Key::Name`].
  fn from(name: String) -> Self {
    Self::Name(name)
  }
}

impl ToLua for Key {
  fn to_lua(&self) -> String {
    match self {
      Self::Name(name) => name.to_lua(),
      Self::Code(code) => format!("code:{code}").to_lua(),
      Self::Mouse(button) => format!("mouse:{button}").to_lua(),
    }
  }
}
