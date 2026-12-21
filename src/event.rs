//! Events, and parsing them from lines of the event socket.

/// A workspace named in an event.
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

/// One notification from the event socket. Workspace events use the `v2`
/// forms, which carry the workspace address on every Hyprland version.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
  /// The focused workspace changed (`workspacev2`).
  Workspace(EventWorkspace),
  /// A workspace was created (`createworkspacev2`).
  CreateWorkspace(EventWorkspace),
  /// A workspace was destroyed (`destroyworkspacev2`).
  DestroyWorkspace(EventWorkspace),
  /// A workspace moved to another monitor (`moveworkspacev2`).
  MoveWorkspace {
    /// The workspace that moved.
    workspace: EventWorkspace,
    /// Name of the monitor it moved to.
    monitor: String,
  },
  /// A workspace was renamed (`renameworkspace`).
  RenameWorkspace {
    /// Address of the renamed workspace.
    address: String,
    /// Its new display name.
    name: String,
  },
  /// Focus moved to another monitor (`focusedmonv2`).
  FocusedMonitor {
    /// Name of the newly focused monitor.
    monitor: String,
    /// Address of the workspace it shows.
    workspace: String,
  },
  /// A window asked for attention (`urgent`).
  Urgent {
    /// Window address in `0x` hex form, as in [`crate::Client::address`].
    window: String,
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
    "workspacev2" => Event::Workspace(workspace(data)?),
    "createworkspacev2" => Event::CreateWorkspace(workspace(data)?),
    "destroyworkspacev2" => Event::DestroyWorkspace(workspace(data)?),
    "moveworkspacev2" => {
      let (moved, monitor) = data.rsplit_once(',')?;
      Event::MoveWorkspace {
        workspace: workspace(moved)?,
        monitor: monitor.to_owned(),
      }
    }
    "renameworkspace" => {
      let EventWorkspace { address, name } = workspace(data)?;
      Event::RenameWorkspace { address, name }
    }
    "focusedmonv2" => {
      let (monitor, workspace) = data.split_once(',')?;
      Event::FocusedMonitor {
        monitor: monitor.to_owned(),
        workspace: workspace.to_owned(),
      }
    }
    "urgent" => Event::Urgent {
      window: window_address(data)?,
    },
    "activelayout" => {
      let (keyboard, layout) = data.split_once(',')?;
      Event::ActiveLayout {
        keyboard: keyboard.to_owned(),
        layout: layout.to_owned(),
      }
    }
    "submap" => Event::Submap(data.to_owned()),
    _ => return None,
  })
}

/// Parses `address,name`. The name may contain commas.
fn workspace(data: &str) -> Option<EventWorkspace> {
  let (address, name) = data.split_once(',')?;
  (!address.is_empty()).then(|| EventWorkspace::new(address, name))
}

/// Gives a window address the `0x` prefix that query replies use. `None` if
/// it is empty.
fn window_address(raw: &str) -> Option<String> {
  let digits = raw.strip_prefix("0x").unwrap_or(raw);
  (!digits.is_empty()).then(|| format!("0x{digits}"))
}
