//! Typed replies to queries. Fields Hyprland adds later are ignored.

mod animation;
mod bind;
mod client;
mod cursor;
mod device;
mod edges;
mod layer;
mod monitor;
mod option;
mod plugin;
mod property;
mod status;
mod version;
mod wire;
mod workspace;
mod workspace_rule;

pub use animation::{Animation, Animations, Bezier};
pub use bind::{Bind, GlobalShortcut};
pub use client::{Client, Decoration, FullscreenMode};
pub use cursor::CursorPosition;
pub use device::{Devices, InputDevice, Keyboard, Mouse, Tablet};
pub use edges::Edges;
pub use layer::{Layer, MonitorLayers};
pub use monitor::{HardwareDetails, Monitor};
pub use option::{ConfigOption, OptionChoice, OptionDescription, OptionValue};
pub use plugin::Plugin;
pub use property::PropertyValue;
pub use status::{ConfigProvider, Status};
pub use version::Version;
pub use workspace::{Workspace, WorkspaceKind, WorkspaceRef};
pub use workspace_rule::WorkspaceRule;
