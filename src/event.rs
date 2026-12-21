//! Events, and parsing them from lines of the event socket.

/// A workspace named in an event.
///
/// Hyprland sends `address,name` without quoting. A named workspace whose
/// address contains a comma is read correctly while its name equals its
/// address. Once it is renamed, nothing marks where the address ends, and it
/// is taken to end at the first comma.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct EventWorkspace {
  /// The workspace's identity, matching [`crate::Workspace::address`]: a
  /// string such as `2` or `special:scratch` on Hyprland 0.57 and later, the
  /// workspace ID before that.
  pub address: String,
  /// Display name.
  pub name: String,
}

impl EventWorkspace {
  /// Names a workspace by its address and display name.
  pub fn new(address: impl Into<String>, name: impl Into<String>) -> Self {
    Self {
      address: address.into(),
      name: name.into(),
    }
  }
}

/// What a screen share shows.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScreencastSource {
  /// A whole monitor.
  Monitor,
  /// One window.
  Window,
  /// Part of a monitor.
  Region,
  /// One workspace.
  Workspace,
  /// A source this crate does not recognise, as Hyprland named it.
  Other(String),
}

/// One notification from the event socket.
///
/// Hyprland sends some changes twice, in an old form and then in a `v2` form.
/// The variant with the plain name is the `v2` form, and the `V1` suffix marks
/// the old one. Handle only one of the two. The plain one is preferred, except
/// where [`Event::ActiveWindowV1`] says otherwise.
///
/// Hyprland cuts an event's data to 1024 bytes, so a long title can arrive
/// shortened.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
  /// A monitor switched to another workspace (`workspacev2`). Not sent for
  /// special workspaces, see [`Event::ActiveSpecial`], or when only the
  /// focused monitor changes, see [`Event::FocusedMonitor`].
  Workspace(EventWorkspace),
  /// Old form of [`Event::Workspace`], which is preferred because it adds the
  /// name (`workspace`). Holds the workspace address, or the name before
  /// Hyprland 0.57.
  WorkspaceV1(String),
  /// A workspace was created (`createworkspacev2`).
  CreateWorkspace(EventWorkspace),
  /// Old form of [`Event::CreateWorkspace`], which is preferred because it
  /// adds the name (`createworkspace`). Holds the workspace address, or the
  /// name before Hyprland 0.57.
  CreateWorkspaceV1(String),
  /// A workspace was destroyed (`destroyworkspacev2`).
  DestroyWorkspace(EventWorkspace),
  /// Old form of [`Event::DestroyWorkspace`], which is preferred because it
  /// adds the name (`destroyworkspace`). Holds the workspace address, or the
  /// name before Hyprland 0.57.
  DestroyWorkspaceV1(String),
  /// A workspace moved to another monitor (`moveworkspacev2`). A monitor name
  /// containing a comma is misread.
  MoveWorkspace {
    /// The workspace that moved.
    workspace: EventWorkspace,
    /// Name of the monitor it moved to.
    monitor: String,
  },
  /// Old form of [`Event::MoveWorkspace`], which is preferred because it adds
  /// the name (`moveworkspace`). A monitor name containing a comma is misread.
  MoveWorkspaceV1 {
    /// Address of the workspace that moved, or its name before Hyprland 0.57.
    workspace: String,
    /// Name of the monitor it moved to.
    monitor: String,
  },
  /// A workspace was renamed (`renameworkspace`). The address stays the same.
  /// An address containing a comma is misread unless the new name equals it.
  RenameWorkspace {
    /// Address of the renamed workspace.
    address: String,
    /// Its new display name.
    name: String,
  },
  /// A numbered workspace got another number, which changes its address
  /// (`changeworkspaceid`).
  ChangeWorkspaceId {
    /// The address it had.
    old_address: String,
    /// The address it has from here on.
    new_address: String,
  },
  /// A special workspace opened or closed on a monitor (`activespecialv2`).
  /// One replacing another on the same monitor sends no close. A monitor name
  /// containing a comma is misread.
  ActiveSpecial {
    /// The workspace that opened, or `None` if one closed.
    workspace: Option<EventWorkspace>,
    /// Name of the monitor.
    monitor: String,
  },
  /// Old form of [`Event::ActiveSpecial`], which is preferred because it adds
  /// the name (`activespecial`). A monitor name containing a comma is misread.
  ActiveSpecialV1 {
    /// Address of the workspace that opened, or its name before Hyprland 0.57.
    /// `None` if one closed.
    workspace: Option<String>,
    /// Name of the monitor.
    monitor: String,
  },
  /// Focus moved to another monitor (`focusedmonv2`). A monitor name
  /// containing a comma is misread.
  FocusedMonitor {
    /// Name of the newly focused monitor.
    monitor: String,
    /// Address of the workspace it shows, empty if it has none.
    workspace: String,
  },
  /// Old form of [`Event::FocusedMonitor`], which is preferred because its
  /// workspace is empty rather than `?` when there is none (`focusedmon`). A
  /// monitor name containing a comma is misread.
  FocusedMonitorV1 {
    /// Name of the newly focused monitor.
    monitor: String,
    /// Address of the workspace it shows, or its name before Hyprland 0.57.
    /// `?` if it has none.
    workspace: String,
  },
  /// A monitor was connected or enabled (`monitoraddedv2`).
  MonitorAdded {
    /// Numeric ID, matching [`crate::Monitor::id`].
    id: i64,
    /// Name of the monitor.
    monitor: String,
    /// Make, model and serial number, with any commas removed by Hyprland.
    description: String,
  },
  /// Old form of [`Event::MonitorAdded`], which is preferred because it adds
  /// the ID and description (`monitoradded`). Holds the monitor's name.
  MonitorAddedV1(String),
  /// A monitor was disconnected or disabled (`monitorremovedv2`).
  MonitorRemoved {
    /// The numeric ID it had.
    id: i64,
    /// Name of the monitor.
    monitor: String,
    /// Make, model and serial number, with any commas removed by Hyprland.
    description: String,
  },
  /// Old form of [`Event::MonitorRemoved`], which is preferred because it adds
  /// the ID and description (`monitorremoved`). Holds the monitor's name.
  MonitorRemovedV1(String),
  /// A window opened (`openwindow`). Sent before the window can be focused.
  ///
  /// The format is ambiguous when the workspace address or the class contains
  /// a comma. Each of the first three fields is taken to end at the next
  /// comma, so such an event has parts of one field in the next. Look the
  /// window up in [`crate::query::Clients`] by its address, which is always
  /// right.
  OpenWindow {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
    /// Address of its workspace, or its name before Hyprland 0.57.
    workspace: String,
    /// Window class.
    class: String,
    /// Window title.
    title: String,
  },
  /// A window closed (`closewindow`).
  CloseWindow {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
  },
  /// Focus moved to another window, or the focused window's title or class
  /// changed (`activewindowv2`). Preferred over [`Event::ActiveWindowV1`] for
  /// knowing which window has focus.
  ActiveWindow {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    /// `None` if no window has focus.
    window: Option<String>,
  },
  /// Old form of [`Event::ActiveWindow`] (`activewindow`). Preferred only for
  /// showing the title, because it does not say which window it is. A class
  /// containing a comma is misread.
  ActiveWindowV1 {
    /// Window class. It and the title are empty if no window has focus.
    class: String,
    /// Window title.
    title: String,
  },
  /// A window moved to another workspace (`movewindowv2`).
  MoveWindow {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
    /// The workspace it moved to.
    workspace: EventWorkspace,
  },
  /// Old form of [`Event::MoveWindow`], which is preferred because it adds the
  /// workspace's name (`movewindow`).
  MoveWindowV1 {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
    /// Address of the workspace it moved to, or its name before Hyprland
    /// 0.57.
    workspace: String,
  },
  /// A window's title changed (`windowtitlev2`).
  WindowTitle {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
    /// The new title.
    title: String,
  },
  /// Old form of [`Event::WindowTitle`], which is preferred because it adds
  /// the title (`windowtitle`).
  WindowTitleV1 {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
  },
  /// A window became floating or tiled (`changefloatingmode`).
  ChangeFloatingMode {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
    /// Whether it is floating.
    floating: bool,
  },
  /// A window became fullscreen or maximized, or stopped being so
  /// (`fullscreen`). Holds whether it is either. The event does not say which
  /// window.
  Fullscreen(bool),
  /// A window was pinned or unpinned (`pin`).
  Pin {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
    /// Whether it is pinned.
    pinned: bool,
  },
  /// A taskbar asked to minimize or restore a window (`minimized`). Hyprland
  /// does neither itself.
  Minimized {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
    /// Whether it should be minimized.
    minimized: bool,
  },
  /// A window asked for attention (`urgent`).
  Urgent {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
  },
  /// An application rang the system bell (`bell`).
  Bell {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    /// `None` if the application named no window.
    window: Option<String>,
  },
  /// A window was killed by a click in kill mode (`kill`), which
  /// [`command::Kill`](crate::command::Kill) starts.
  Kill {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
  },
  /// A window group was created or dissolved (`togglegroup`).
  ToggleGroup {
    /// Address in `0x` hex form of the window the group was created from, or
    /// of its first window when dissolved.
    window: String,
    /// Whether the group was created.
    grouped: bool,
  },
  /// A dispatcher moved a window into a group (`moveintogroup`).
  MoveIntoGroup {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
  },
  /// A dispatcher moved a window out of a group (`moveoutofgroup`).
  MoveOutOfGroup {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
  },
  /// All groups were locked or unlocked (`lockgroups`). Holds whether they
  /// are locked.
  LockGroups(bool),
  /// A layer surface, such as a bar or notification, appeared (`openlayer`).
  OpenLayer {
    /// The namespace its application gave it, which can be empty.
    namespace: String,
  },
  /// A layer surface disappeared (`closelayer`).
  CloseLayer {
    /// The namespace its application gave it, which can be empty.
    namespace: String,
  },
  /// A keyboard switched layout (`activelayout`).
  ActiveLayout {
    /// Keyboard device name.
    keyboard: String,
    /// Human-readable layout name.
    layout: String,
  },
  /// The active submap (bind mode) changed; empty for the default (`submap`).
  Submap(String),
  /// Screen sharing started or stopped (`screencastv2`). A share with few new
  /// frames can stop and start repeatedly.
  Screencast {
    /// Whether sharing is on.
    active: bool,
    /// What is shared.
    source: ScreencastSource,
    /// Name of the monitor for a monitor or region, title of the window, or
    /// address of the workspace.
    name: String,
  },
  /// Old form of [`Event::Screencast`], which is preferred because it adds
  /// the name (`screencast`).
  ScreencastV1 {
    /// Whether sharing is on.
    active: bool,
    /// What is shared.
    source: ScreencastSource,
  },
  /// The config was reloaded, with or without errors (`configreloaded`).
  ConfigReloaded,
  /// Text sent with the [`dispatch::Event`](crate::dispatch::Event) dispatcher
  /// (`custom`).
  Custom(String),
  /// Any event this crate does not recognise, or a known one it cannot read.
  Unknown {
    /// Event name, the part before `>>`.
    name: String,
    /// Raw event data, the part after `>>`.
    data: String,
  },
}

impl Event {
  /// Parses one event line, without its line ending. Never fails: anything
  /// unreadable becomes [`Event::Unknown`].
  ///
  /// ```
  /// use hyprland_socket::Event;
  ///
  /// let event = Event::parse("submap>>resize");
  /// assert_eq!(event, Event::Submap("resize".to_owned()));
  /// ```
  pub fn parse(line: &str) -> Self {
    let (name, data) = line.split_once(">>").unwrap_or((line, ""));

    parse_known(name, data).unwrap_or_else(|| Self::Unknown {
      name: name.to_owned(),
      data: data.to_owned(),
    })
  }
}

/// Parses the data of the event called `name`, or returns `None` if the event
/// is not known or its data is malformed.
fn parse_known(name: &str, data: &str) -> Option<Event> {
  Some(match name {
    "workspace" => Event::WorkspaceV1(required(data)?),
    "workspacev2" => Event::Workspace(workspace(data)?),
    "createworkspace" => Event::CreateWorkspaceV1(required(data)?),
    "createworkspacev2" => Event::CreateWorkspace(workspace(data)?),
    "destroyworkspace" => Event::DestroyWorkspaceV1(required(data)?),
    "destroyworkspacev2" => Event::DestroyWorkspace(workspace(data)?),
    "moveworkspace" => {
      let (moved, monitor) = data.rsplit_once(',')?;

      Event::MoveWorkspaceV1 {
        workspace: required(moved)?,
        monitor: required(monitor)?,
      }
    }
    "moveworkspacev2" => {
      let (moved, monitor) = data.rsplit_once(',')?;

      Event::MoveWorkspace {
        workspace: workspace(moved)?,
        monitor: required(monitor)?,
      }
    }
    "renameworkspace" => {
      let EventWorkspace { address, name } = workspace(data)?;

      Event::RenameWorkspace { address, name }
    }
    "changeworkspaceid" => {
      let (old, new) = data.split_once(',')?;

      Event::ChangeWorkspaceId {
        old_address: workspace_number(old)?,
        new_address: workspace_number(new)?,
      }
    }
    "activespecial" => {
      let (opened, monitor) = data.rsplit_once(',')?;

      Event::ActiveSpecialV1 {
        workspace: required(opened),
        monitor: required(monitor)?,
      }
    }
    "activespecialv2" => {
      let (opened, monitor) = data.rsplit_once(',')?;

      Event::ActiveSpecial {
        workspace: match opened {
          "," => None,
          _ => Some(workspace(opened)?),
        },
        monitor: required(monitor)?,
      }
    }
    "focusedmon" => {
      let (monitor, workspace) = data.split_once(',')?;

      Event::FocusedMonitorV1 {
        monitor: required(monitor)?,
        workspace: required(workspace)?,
      }
    }
    "focusedmonv2" => {
      let (monitor, workspace) = data.split_once(',')?;

      Event::FocusedMonitor {
        monitor: required(monitor)?,
        workspace: workspace.to_owned(),
      }
    }
    "monitoradded" => Event::MonitorAddedV1(required(data)?),
    "monitoraddedv2" => {
      let (id, monitor, description) = monitor(data)?;

      Event::MonitorAdded {
        id,
        monitor,
        description,
      }
    }
    "monitorremoved" => Event::MonitorRemovedV1(required(data)?),
    "monitorremovedv2" => {
      let (id, monitor, description) = monitor(data)?;

      Event::MonitorRemoved {
        id,
        monitor,
        description,
      }
    }
    "openwindow" => {
      let mut fields = data.splitn(4, ',');

      Event::OpenWindow {
        window: window_address(fields.next()?)?,
        workspace: fields.next()?.to_owned(),
        class: fields.next()?.to_owned(),
        title: fields.next()?.to_owned(),
      }
    }
    "closewindow" => Event::CloseWindow {
      window: window_address(data)?,
    },
    "activewindow" => {
      let (class, title) = data.split_once(',')?;

      Event::ActiveWindowV1 {
        class: class.to_owned(),
        title: title.to_owned(),
      }
    }
    "activewindowv2" => Event::ActiveWindow {
      window: optional_window(data)?,
    },
    "movewindow" => {
      let (window, moved_to) = data.split_once(',')?;

      Event::MoveWindowV1 {
        window: window_address(window)?,
        workspace: required(moved_to)?,
      }
    }
    "movewindowv2" => {
      let (window, moved_to) = data.split_once(',')?;

      Event::MoveWindow {
        window: window_address(window)?,
        workspace: workspace(moved_to)?,
      }
    }
    "windowtitle" => Event::WindowTitleV1 {
      window: window_address(data)?,
    },
    "windowtitlev2" => {
      let (window, title) = data.split_once(',')?;

      Event::WindowTitle {
        window: window_address(window)?,
        title: title.to_owned(),
      }
    }
    "changefloatingmode" => {
      let (window, floating) = data.split_once(',')?;

      Event::ChangeFloatingMode {
        window: window_address(window)?,
        floating: flag(floating)?,
      }
    }
    "fullscreen" => Event::Fullscreen(flag(data)?),
    "pin" => {
      let (window, pinned) = data.split_once(',')?;

      Event::Pin {
        window: window_address(window)?,
        pinned: flag(pinned)?,
      }
    }
    "minimized" => {
      let (window, minimized) = data.split_once(',')?;

      Event::Minimized {
        window: window_address(window)?,
        minimized: flag(minimized)?,
      }
    }
    "urgent" => Event::Urgent {
      window: window_address(data)?,
    },
    "bell" => Event::Bell {
      window: optional_window(data)?,
    },
    "kill" => Event::Kill {
      window: window_address(data)?,
    },
    "togglegroup" => {
      let (grouped, window) = data.split_once(',')?;

      Event::ToggleGroup {
        window: window_address(window)?,
        grouped: flag(grouped)?,
      }
    }
    "moveintogroup" => Event::MoveIntoGroup {
      window: window_address(data)?,
    },
    "moveoutofgroup" => Event::MoveOutOfGroup {
      window: window_address(data)?,
    },
    "lockgroups" => Event::LockGroups(flag(data)?),
    "openlayer" => Event::OpenLayer {
      namespace: data.to_owned(),
    },
    "closelayer" => Event::CloseLayer {
      namespace: data.to_owned(),
    },
    "activelayout" => {
      let (keyboard, layout) = data.split_once(',')?;

      Event::ActiveLayout {
        keyboard: keyboard.to_owned(),
        layout: layout.to_owned(),
      }
    }
    "submap" => Event::Submap(data.to_owned()),
    "screencast" => {
      let (active, source) = data.split_once(',')?;

      Event::ScreencastV1 {
        active: flag(active)?,
        source: screencast_source(source)?,
      }
    }
    "screencastv2" => {
      let mut fields = data.splitn(3, ',');

      Event::Screencast {
        active: flag(fields.next()?)?,
        source: screencast_source(fields.next()?)?,
        name: fields.next()?.to_owned(),
      }
    }
    "configreloaded" if data.is_empty() => Event::ConfigReloaded,
    "custom" => Event::Custom(data.to_owned()),
    _ => return None,
  })
}

/// Takes a field that is never empty in a well-formed event. `None` if it is.
fn required(field: &str) -> Option<String> {
  (!field.is_empty()).then(|| field.to_owned())
}

/// Parses `address,name`, where both may contain commas. Two equal halves are
/// an address and the same name. Otherwise the address ends at the first
/// comma. `None` if the address is empty.
fn workspace(data: &str) -> Option<EventWorkspace> {
  let halves = data
    .split_at_checked(data.len() / 2)
    .and_then(|(address, rest)| Some((address, rest.strip_prefix(',')?)))
    .filter(|(address, name)| address == name);
  let (address, name) = halves.or_else(|| data.split_once(','))?;

  (!address.is_empty()).then(|| EventWorkspace::new(address, name))
}

/// Takes the address of a numbered workspace. `None` if it is not a number.
fn workspace_number(field: &str) -> Option<String> {
  field.parse::<i64>().is_ok().then(|| field.to_owned())
}

/// Parses `id,name,description`, where only the name may contain commas.
fn monitor(data: &str) -> Option<(i64, String, String)> {
  let (id, rest) = data.split_once(',')?;
  let (name, description) = rest.rsplit_once(',')?;

  Some((id.parse().ok()?, required(name)?, description.to_owned()))
}

/// Takes a `1` or `0`. `None` for anything else.
fn flag(field: &str) -> Option<bool> {
  match field {
    "1" => Some(true),
    "0" => Some(false),
    _ => None,
  }
}

/// Reads the source of a screen share, a word on Hyprland 0.57 and later and a
/// number before that. `None` if it is empty.
fn screencast_source(field: &str) -> Option<ScreencastSource> {
  Some(match field {
    "" => return None,
    "monitor" | "0" => ScreencastSource::Monitor,
    "window" | "1" => ScreencastSource::Window,
    "region" => ScreencastSource::Region,
    "workspace" => ScreencastSource::Workspace,
    other => ScreencastSource::Other(other.to_owned()),
  })
}

/// Gives a window address the `0x` prefix that query replies use. `None` if
/// it is not a hex number.
fn window_address(raw: &str) -> Option<String> {
  let digits = raw.strip_prefix("0x").unwrap_or(raw);
  let is_hex = !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_hexdigit());

  is_hex.then(|| format!("0x{digits}"))
}

/// Reads a window address that is empty when there is no window, which gives
/// `Some(None)`. `None` if it is neither empty nor an address.
fn optional_window(raw: &str) -> Option<Option<String>> {
  if raw.is_empty() {
    Some(None)
  } else {
    window_address(raw).map(Some)
  }
}
