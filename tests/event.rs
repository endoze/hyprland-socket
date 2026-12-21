//! Event lines through the pure core.

use hyprland_socket::{Event, EventWorkspace, ScreencastSource};

/// Shorthand for the workspace an event names.
fn ws(address: &str, name: &str) -> EventWorkspace {
  EventWorkspace::new(address, name)
}

#[test]
fn workspace_events_carry_the_address() {
  assert_eq!(
    Event::parse("workspacev2>>2,2"),
    Event::Workspace(ws("2", "2"))
  );
  assert_eq!(
    Event::parse("createworkspacev2>>special:chat,special:chat"),
    Event::CreateWorkspace(ws("special:chat", "special:chat"))
  );
  assert_eq!(
    Event::parse("destroyworkspacev2>>special:chat,special:chat"),
    Event::DestroyWorkspace(ws("special:chat", "special:chat"))
  );
  assert_eq!(
    Event::parse("moveworkspacev2>>3,3,HDMI-A-1"),
    Event::MoveWorkspace {
      workspace: ws("3", "3"),
      monitor: "HDMI-A-1".to_owned()
    }
  );
  assert_eq!(
    Event::parse("focusedmonv2>>DP-1,special:chat"),
    Event::FocusedMonitor {
      monitor: "DP-1".to_owned(),
      workspace: "special:chat".to_owned()
    }
  );
}

#[test]
fn workspace_events_before_057_carry_the_id_as_address() {
  assert_eq!(
    Event::parse("destroyworkspacev2>>-98,special:magic"),
    Event::DestroyWorkspace(ws("-98", "special:magic"))
  );
  assert_eq!(
    Event::parse("focusedmonv2>>DP-1,4"),
    Event::FocusedMonitor {
      monitor: "DP-1".to_owned(),
      workspace: "4".to_owned()
    }
  );
}

#[test]
fn names_containing_commas_come_through_whole() {
  assert_eq!(
    Event::parse("moveworkspacev2>>3,code, misc,HDMI-A-1"),
    Event::MoveWorkspace {
      workspace: ws("3", "code, misc"),
      monitor: "HDMI-A-1".to_owned()
    }
  );
  assert_eq!(
    Event::parse("renameworkspace>>3,code, misc"),
    Event::RenameWorkspace {
      address: "3".to_owned(),
      name: "code, misc".to_owned()
    }
  );
  assert_eq!(
    Event::parse("activelayout>>example-keyboard,English (US, intl., with dead keys)"),
    Event::ActiveLayout {
      keyboard: "example-keyboard".to_owned(),
      layout: "English (US, intl., with dead keys)".to_owned()
    }
  );
}

#[test]
fn urgent_names_the_window_as_queries_do() {
  let urgent = Event::Urgent {
    window: "0x5581c0a10040".to_owned(),
  };

  assert_eq!(Event::parse("urgent>>5581c0a10040"), urgent);
  assert_eq!(Event::parse("urgent>>0x5581c0a10040"), urgent);
}

#[test]
fn the_default_submap_is_empty() {
  assert_eq!(Event::parse("submap>>"), Event::Submap(String::new()));
  assert_eq!(
    Event::parse("submap>>resize"),
    Event::Submap("resize".to_owned())
  );
}

#[test]
fn unreadable_lines_become_unknown_events_with_their_raw_text() {
  for (line, name, data) in [
    ("destroyworkspacev2>>", "destroyworkspacev2", ""),
    ("moveworkspacev2>>1", "moveworkspacev2", "1"),
    ("workspacev2>>,2", "workspacev2", ",2"),
    ("urgent>>", "urgent", ""),
    ("urgent>>not an address", "urgent", "not an address"),
    ("workspace>>", "workspace", ""),
    ("moveworkspacev2>>1,1,", "moveworkspacev2", "1,1,"),
    (
      "activespecialv2>>,name,DP-1",
      "activespecialv2",
      ",name,DP-1",
    ),
    ("changeworkspaceid>>3,code", "changeworkspaceid", "3,code"),
    ("monitoraddedv2>>one,DP-1,", "monitoraddedv2", "one,DP-1,"),
    ("activewindowv2>>,", "activewindowv2", ","),
    (
      "openwindow>>5581c0a10030,2,class",
      "openwindow",
      "5581c0a10030,2,class",
    ),
    (
      "changefloatingmode>>5581c0a10030,2",
      "changefloatingmode",
      "5581c0a10030,2",
    ),
    ("fullscreen>>", "fullscreen", ""),
    ("screencast>>1,", "screencast", "1,"),
    ("screencastv2>>1,monitor", "screencastv2", "1,monitor"),
    ("configreloaded>>now", "configreloaded", "now"),
    ("addedlater>>a,b>>c", "addedlater", "a,b>>c"),
    ("garbage", "garbage", ""),
    ("", "", ""),
  ] {
    assert_eq!(
      Event::parse(line),
      Event::Unknown {
        name: name.to_owned(),
        data: data.to_owned()
      },
      "{line:?}"
    );
  }
}

/// Checks a fixture file line by line against the events it should give.
fn assert_events(fixture: &str, expected: &[Event]) {
  let lines: Vec<_> = fixture.lines().collect();

  for (line, event) in lines.iter().zip(expected) {
    assert_eq!(Event::parse(line), *event, "{line:?}");
  }

  assert_eq!(lines.len(), expected.len());
}

#[test]
fn captured_lines_become_typed_events() {
  let editor = || "0x5581c0a10030".to_owned();
  let preview = || "0x5581c0a10040".to_owned();
  let headless = || "HS-TEST".to_owned();
  let notes = || ws("notes, misc", "notes, misc");
  let chat = || ws("special:chat", "special:chat");

  assert_events(
    include_str!("fixtures/events/captured.txt"),
    &[
      Event::CreateWorkspaceV1("3".to_owned()),
      Event::CreateWorkspace(ws("3", "3")),
      Event::MonitorAddedV1(headless()),
      Event::MonitorAdded {
        id: 0,
        monitor: headless(),
        description: String::new(),
      },
      Event::OpenLayer {
        namespace: "example-panel".to_owned(),
      },
      Event::FocusedMonitorV1 {
        monitor: headless(),
        workspace: "3".to_owned(),
      },
      Event::FocusedMonitor {
        monitor: headless(),
        workspace: "3".to_owned(),
      },
      Event::DestroyWorkspaceV1("3".to_owned()),
      Event::DestroyWorkspace(ws("3", "3")),
      Event::OpenWindow {
        window: editor(),
        workspace: "41".to_owned(),
        class: "org.example.editor".to_owned(),
        title: "Example page, with a comma".to_owned(),
      },
      Event::WindowTitleV1 { window: editor() },
      Event::WindowTitle {
        window: editor(),
        title: "Example draft, second version".to_owned(),
      },
      Event::ActiveWindowV1 {
        class: "org.example.editor".to_owned(),
        title: "Example draft, second version".to_owned(),
      },
      Event::ActiveWindow {
        window: Some(editor()),
      },
      Event::RenameWorkspace {
        address: "41".to_owned(),
        name: "code, misc".to_owned(),
      },
      Event::ChangeFloatingMode {
        window: editor(),
        floating: true,
      },
      Event::Pin {
        window: editor(),
        pinned: true,
      },
      Event::Fullscreen(true),
      Event::ChangeWorkspaceId {
        old_address: "41".to_owned(),
        new_address: "42".to_owned(),
      },
      Event::ToggleGroup {
        window: editor(),
        grouped: true,
      },
      Event::MoveIntoGroup { window: preview() },
      Event::MoveOutOfGroup { window: preview() },
      Event::ToggleGroup {
        window: editor(),
        grouped: false,
      },
      Event::Minimized {
        window: editor(),
        minimized: true,
      },
      Event::CreateWorkspaceV1("notes, misc".to_owned()),
      Event::CreateWorkspace(notes()),
      Event::MoveWindowV1 {
        window: preview(),
        workspace: "notes, misc".to_owned(),
      },
      Event::MoveWindow {
        window: preview(),
        workspace: notes(),
      },
      Event::WorkspaceV1("notes, misc".to_owned()),
      Event::Workspace(notes()),
      Event::MoveWorkspaceV1 {
        workspace: "42".to_owned(),
        monitor: "DP-3".to_owned(),
      },
      Event::MoveWorkspace {
        workspace: ws("42", "code, misc"),
        monitor: "DP-3".to_owned(),
      },
      Event::CreateWorkspaceV1("special:chat".to_owned()),
      Event::CreateWorkspace(chat()),
      Event::ActiveSpecialV1 {
        workspace: Some("special:chat".to_owned()),
        monitor: headless(),
      },
      Event::ActiveSpecial {
        workspace: Some(chat()),
        monitor: headless(),
      },
      Event::ActiveSpecialV1 {
        workspace: None,
        monitor: headless(),
      },
      Event::ActiveSpecial {
        workspace: None,
        monitor: headless(),
      },
      Event::CloseWindow { window: editor() },
      Event::ActiveWindowV1 {
        class: String::new(),
        title: String::new(),
      },
      Event::ActiveWindow { window: None },
      Event::DestroyWorkspaceV1("notes, misc".to_owned()),
      Event::DestroyWorkspace(notes()),
      Event::FocusedMonitorV1 {
        monitor: "DP-3".to_owned(),
        workspace: "1".to_owned(),
      },
      Event::FocusedMonitor {
        monitor: "DP-3".to_owned(),
        workspace: "1".to_owned(),
      },
      Event::MonitorRemovedV1(headless()),
      Event::MonitorRemoved {
        id: 0,
        monitor: headless(),
        description: String::new(),
      },
      Event::CloseLayer {
        namespace: "example-panel".to_owned(),
      },
    ],
  );
}

#[test]
fn hand_written_lines_become_typed_events() {
  let chat_window = || "0x5581c0a10040".to_owned();
  let hdmi = || "HDMI-A-1".to_owned();
  let description = || "Example Corp Example Display 27 EX0001".to_owned();
  let screencast = |active, source, name: &str| Event::Screencast {
    active,
    source,
    name: name.to_owned(),
  };

  assert_events(
    include_str!("fixtures/events/hand-written.txt"),
    &[
      Event::MoveWorkspaceV1 {
        workspace: "code, misc".to_owned(),
        monitor: hdmi(),
      },
      Event::MoveWorkspace {
        workspace: ws("code, misc", "code, misc"),
        monitor: hdmi(),
      },
      Event::FocusedMonitorV1 {
        monitor: hdmi(),
        workspace: "?".to_owned(),
      },
      Event::FocusedMonitor {
        monitor: hdmi(),
        workspace: String::new(),
      },
      Event::MonitorAdded {
        id: 1,
        monitor: hdmi(),
        description: description(),
      },
      Event::MonitorRemoved {
        id: 1,
        monitor: hdmi(),
        description: description(),
      },
      Event::Urgent {
        window: chat_window(),
      },
      Event::Bell {
        window: Some(chat_window()),
      },
      Event::Bell { window: None },
      Event::Kill {
        window: chat_window(),
      },
      Event::LockGroups(true),
      Event::ActiveLayout {
        keyboard: "example-keyboard".to_owned(),
        layout: "English (US, intl., with dead keys)".to_owned(),
      },
      Event::Submap("resize".to_owned()),
      Event::Submap(String::new()),
      Event::ScreencastV1 {
        active: true,
        source: ScreencastSource::Monitor,
      },
      screencast(true, ScreencastSource::Monitor, "DP-1"),
      Event::ScreencastV1 {
        active: false,
        source: ScreencastSource::Window,
      },
      screencast(
        false,
        ScreencastSource::Window,
        "Example page, with a comma",
      ),
      screencast(true, ScreencastSource::Region, "DP-1"),
      screencast(true, ScreencastSource::Workspace, "code, misc"),
      Event::ConfigReloaded,
      Event::Custom("example>>data, with a comma".to_owned()),
    ],
  );
}

#[test]
fn every_event_name_has_a_fixture_that_is_not_unknown() {
  let names = [
    "activelayout",
    "activespecial",
    "activespecialv2",
    "activewindow",
    "activewindowv2",
    "bell",
    "changefloatingmode",
    "changeworkspaceid",
    "closelayer",
    "closewindow",
    "configreloaded",
    "createworkspace",
    "createworkspacev2",
    "custom",
    "destroyworkspace",
    "destroyworkspacev2",
    "focusedmon",
    "focusedmonv2",
    "fullscreen",
    "kill",
    "lockgroups",
    "minimized",
    "monitoradded",
    "monitoraddedv2",
    "monitorremoved",
    "monitorremovedv2",
    "moveintogroup",
    "moveoutofgroup",
    "movewindow",
    "movewindowv2",
    "moveworkspace",
    "moveworkspacev2",
    "openlayer",
    "openwindow",
    "pin",
    "renameworkspace",
    "screencast",
    "screencastv2",
    "submap",
    "togglegroup",
    "urgent",
    "windowtitle",
    "windowtitlev2",
    "workspace",
    "workspacev2",
  ];
  let typed: Vec<_> = concat!(
    include_str!("fixtures/events/captured.txt"),
    include_str!("fixtures/events/hand-written.txt")
  )
  .lines()
  .filter(|line| !matches!(Event::parse(line), Event::Unknown { .. }))
  .filter_map(|line| line.split_once(">>"))
  .map(|(name, _)| name)
  .collect();

  for name in names {
    assert!(typed.contains(&name), "{name}");
  }
}

#[test]
fn a_workspace_address_containing_a_comma_is_read_only_while_it_equals_the_name() {
  assert_eq!(
    Event::parse("workspacev2>>a,b,c,a,b,c"),
    Event::Workspace(ws("a,b,c", "a,b,c"))
  );
  assert_eq!(
    Event::parse("workspacev2>>code, misc,renamed"),
    Event::Workspace(ws("code", " misc,renamed"))
  );
}

#[test]
fn screencasts_before_057_number_their_source() {
  assert_eq!(
    Event::parse("screencast>>1,0"),
    Event::ScreencastV1 {
      active: true,
      source: ScreencastSource::Monitor
    }
  );
  assert_eq!(
    Event::parse("screencast>>1,1"),
    Event::ScreencastV1 {
      active: true,
      source: ScreencastSource::Window
    }
  );
}

#[test]
fn an_unrecognised_screencast_source_keeps_its_text() {
  assert_eq!(
    Event::parse("screencast>>1,camera"),
    Event::ScreencastV1 {
      active: true,
      source: ScreencastSource::Other("camera".to_owned())
    }
  );
}
